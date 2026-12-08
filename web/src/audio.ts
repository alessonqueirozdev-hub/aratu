// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// The sound of the editor. Manguebyte's engine plays almost every voice: one
// engine, one numbered part of it for each part of the piece, with the
// part's effects and Manguebyte's master bus (a shared reverb, a glue
// compressor, a true-peak limiter). A part that plays Brazilian percussion,
// a golpe or a clap its own sound has no key for gets a second Manguebyte
// part beside it, a drum machine, whose keys play them. Beside Manguebyte,
// the Web Audio stand-in plays a sampled voice whose download to Manguebyte
// failed, and everything when Manguebyte cannot run or the Sounds panel
// turns it off. Each part keeps a
// stand-in chain (high-pass, low-pass, volume, pan, delay and reverb sends)
// for that. In a DAW, the same calls go to the Aratu Bridge plugin instead
// (`useDaw`), which plays them with Manguebyte's engine on a track, in time
// with the DAW; the browser then makes no sound of its own. A part's voice is the code at the head of its chain
// (`bass: bass.slap -> reverb`), from the catalogue in the crate.

import type { AratuEvent, BarInfo, ParamValue, PartInfo, Program, Tuning, VoiceCatalogue } from "./aratu";
import { type Instrument, ManguebyteEngine, type PresetKind } from "../public/manguebyte/engine.js";
import { AratuBridge } from "../public/manguebyte/bridge.js";
import { detailOf, limited } from "./download";
import { type Loaded, Sampler } from "./sampler";
import { encodeWav } from "./wav";

/** Manguebyte's drum notes (General MIDI, and 88 for the golpe), by the
 * names Aratu's events give drums. */
const MB_DRUMS: Record<string, number> = {
  kick: 36,
  snare: 38,
  "side-stick": 37,
  "closed-hat": 42,
  "open-hat": 46,
  ride: 51,
  crash: 49,
  "high-tom": 50,
  "mid-tom": 47,
  "floor-tom": 43,
  "guitar-tap": 88,
};

/** The keys only Manguebyte's drum machine (`drum_kit`) plays, on every
 * kit alike: Aratu's Brazilian percussion, modelled, the hand clap, the
 * shaker and the guitar's golpe. */
const PERC_KEYS: Record<string, number> = {
  clap: 39,
  "agogo-high": 67,
  "agogo-low": 68,
  "cuica-high": 78,
  "cuica-low": 79,
  "triangle-closed": 80,
  "triangle-open": 81,
  shaker: 82,
  "surdo-muted": 86,
  "surdo-open": 87,
  "guitar-tap": 88,
  "pandeiro-thumb": 89,
  "pandeiro-fingers": 90,
  "pandeiro-slap": 91,
  "pandeiro-muted": 92,
  "zabumba-open": 93,
  "zabumba-muted": 94,
  "zabumba-stick": 95,
  "tamborim-open": 96,
  "tamborim-muted": 97,
  "alfaia-open": 98,
  "alfaia-muted": 99,
  "gongue-open": 100,
  "gongue-muted": 101,
  "cajon-bass": 102,
  "cajon-slap": 103,
};

/** What Manguebyte plays a voice with: an instrument, the preset of the
 * instruments that have them, and knobs set when the voice is chosen. A
 * sampled voice not named here plays as an SFZ instrument (`sampler`). */
interface MbVoice {
  kind: Instrument;
  preset?: string;
  knobs?: Record<string, number>;
  /** Effects the voice always has on, with their numbers, as a part of the
   * voice's chain (a rotary chorus on an accordion, tape on a lo-fi kit).
   * Never the filters, the delay or the reverb: the part's defaults set
   * those. A chain that names the effect keeps these numbers. */
  fx?: Record<string, Record<string, number>>;
}

const MB_VOICES: Record<string, MbVoice> = {
  "drums.kit": { kind: "drums" },
  "drums.808": { kind: "drum_kit", preset: "808" },
  "drums.acoustic": { kind: "sampler_kit" },
  "drums.alesson": { kind: "sampler_kit" },
  "guitar.nylon": { kind: "plucked", preset: "nylon_guitar" },
  "guitar.steel": { kind: "plucked", preset: "steel_guitar" },
  "bass.finger": { kind: "plucked", preset: "finger_bass" },
  "bass.slap": { kind: "plucked", preset: "slap_bass" },
  "keys.epiano": { kind: "fm", preset: "electric_piano" },
  "keys.bell": { kind: "fm", preset: "tubular_bell" },
  "keys.organ": { kind: "organ", preset: "jazz" },
  "bass.808": { kind: "kick_bass" },
  "bass.acid": { kind: "acid", preset: "classic" },
  // Manguebyte's synth: two detuned oscillators and a sub through a
  // resonant low-pass, set for each of Aratu's synth voices.
  "bass.synth": {
    kind: "synth",
    knobs: { "synth.wave": 0, "synth.sub": 0.7, "synth.cutoff": 500, "synth.env_amount": 2, "synth.sustain": 0.6 },
  },
  "synth.saw": { kind: "synth", knobs: { "synth.wave": 0, "synth.cutoff": 2500 } },
  "synth.square": { kind: "synth", knobs: { "synth.wave": 1, "synth.cutoff": 2500 } },
  "synth.triangle": { kind: "synth", knobs: { "synth.wave": 2, "synth.cutoff": 4000, "synth.sub": 0.2 } },
  "synth.sine": { kind: "synth", knobs: { "synth.wave": 3, "synth.cutoff": 6000, "synth.sub": 0, "synth.detune": 0 } },
  "synth.pluck": {
    kind: "synth",
    knobs: { "synth.wave": 0, "synth.cutoff": 1800, "synth.decay": 0.25, "synth.sustain": 0, "synth.release": 0.2 },
  },
  "synth.supersaw": { kind: "synth", knobs: { "synth.wave": 0, "synth.detune": 35, "synth.cutoff": 5000, "synth.sub": 0.2 } },
  "synth.pad": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 20,
      "synth.cutoff": 1600,
      "synth.attack": 0.4,
      "synth.sustain": 0.8,
      "synth.release": 1.2,
      "synth.env_amount": 1,
    },
  },
  "synth.strings": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 15,
      "synth.cutoff": 3200,
      "synth.attack": 0.25,
      "synth.sustain": 0.85,
      "synth.release": 0.8,
      "synth.env_amount": 0.5,
    },
  },
  "synth.brass": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 8,
      "synth.cutoff": 1100,
      "synth.attack": 0.06,
      "synth.env_amount": 3,
      "synth.filter_decay": 0.3,
      "synth.sustain": 0.7,
    },
  },
  "synth.lead": { kind: "synth", knobs: { "synth.wave": 1, "synth.detune": 6, "synth.cutoff": 3000, "synth.sub": 0.1 } },
  // Wave 5e: the drum kits, the modelled instruments and the poly synth's
  // presets, each a preset of its kind.
  "drums.909": { kind: "drum_kit", preset: "909" },
  "drums.606": { kind: "drum_kit", preset: "606" },
  "drums.cr78": { kind: "drum_kit", preset: "cr_78" },
  "drums.trap": { kind: "drum_kit", preset: "trap" },
  "drums.techno": { kind: "drum_kit", preset: "techno" },
  "drums.house": { kind: "drum_kit", preset: "house" },
  "drums.dnb": { kind: "drum_kit", preset: "drum_and_bass" },
  "drums.lofi": { kind: "drum_kit", preset: "lo_fi" },
  "drums.modeled": { kind: "drum_kit", preset: "acoustic" },
  "mallets.celesta": { kind: "mallet", preset: "celesta" },
  "mallets.steelpan": { kind: "mallet", preset: "steel_pan" },
  "strings.violin": { kind: "bowed", preset: "violin" },
  "strings.viola": { kind: "bowed", preset: "viola" },
  "strings.cello": { kind: "bowed", preset: "cello" },
  "strings.bass": { kind: "bowed", preset: "double_bass" },
  "strings.section": { kind: "bowed", preset: "string_section" },
  "strings.violin_pizz": { kind: "bowed", preset: "violin_pizzicato" },
  "strings.cello_pizz": { kind: "bowed", preset: "cello_pizzicato" },
  "strings.bass_pizz": { kind: "bowed", preset: "double_bass_pizzicato" },
  "flute": { kind: "wind", preset: "flute" },
  "clarinet": { kind: "wind", preset: "clarinet" },
  "sax": { kind: "wind", preset: "saxophone" },
  "trumpet": { kind: "wind", preset: "trumpet" },
  "trombone": { kind: "wind", preset: "trombone" },
  "choir.aah": { kind: "choir", preset: "aah_choir" },
  "choir.ooh": { kind: "choir", preset: "ooh_choir" },
  "voice.solo": { kind: "choir", preset: "solo_voice" },
  "poly.moog_bass": { kind: "poly", preset: "moog_bass" },
  "poly.reese": { kind: "poly", preset: "reese" },
  "poly.wobble_bass": { kind: "poly", preset: "wobble_bass" },
  "poly.deep_sub": { kind: "poly", preset: "deep_sub" },
  "poly.fm_growl": { kind: "poly", preset: "fm_growl" },
  "poly.house_organ_bass": { kind: "poly", preset: "house_organ_bass" },
  "poly.acid_line": { kind: "poly", preset: "acid_line" },
  "poly.garage_square": { kind: "poly", preset: "garage_square" },
  "poly.wavetable_growl": { kind: "poly", preset: "wavetable_growl" },
  "poly.synthpop_bass": { kind: "poly", preset: "synthpop_bass" },
  "poly.funk_bass": { kind: "poly", preset: "funk_bass" },
  "poly.808_glide": { kind: "poly", preset: "808_glide" },
  "poly.rolling_bass": { kind: "poly", preset: "rolling_bass" },
  "poly.rubber_bass": { kind: "poly", preset: "rubber_bass" },
  "poly.talking_bass": { kind: "poly", preset: "talking_bass" },
  "poly.trance_supersaw": { kind: "poly", preset: "trance_supersaw" },
  "poly.square_lead": { kind: "poly", preset: "square_lead" },
  "poly.sync_lead": { kind: "poly", preset: "sync_lead" },
  "poly.chiptune": { kind: "poly", preset: "chiptune" },
  "poly.hoover": { kind: "poly", preset: "hoover" },
  "poly.mono_saw_lead": { kind: "poly", preset: "mono_saw_lead" },
  "poly.whistle_lead": { kind: "poly", preset: "whistle_lead" },
  "poly.digital_lead": { kind: "poly", preset: "digital_lead" },
  "poly.talking_lead": { kind: "poly", preset: "talking_lead" },
  "poly.screamer": { kind: "poly", preset: "screamer" },
  "poly.future_lead": { kind: "poly", preset: "future_lead" },
  "poly.warm_analog_pad": { kind: "poly", preset: "warm_analog_pad" },
  "poly.string_machine": { kind: "poly", preset: "string_machine" },
  "poly.glass_pad": { kind: "poly", preset: "glass_pad" },
  "poly.dark_drone": { kind: "poly", preset: "dark_drone" },
  "poly.choir_pad": { kind: "poly", preset: "choir_pad" },
  "poly.formant_pad": { kind: "poly", preset: "formant_pad" },
  "poly.pwm_pad": { kind: "poly", preset: "pwm_pad" },
  "poly.shimmer_pad": { kind: "poly", preset: "shimmer_pad" },
  "poly.evolving_spectra": { kind: "poly", preset: "evolving_spectra" },
  "poly.soft_sine_pad": { kind: "poly", preset: "soft_sine_pad" },
  "poly.comb_wash": { kind: "poly", preset: "comb_wash" },
  "poly.sweep_pad": { kind: "poly", preset: "sweep_pad" },
  "poly.house_pluck": { kind: "poly", preset: "house_pluck" },
  "poly.bell_pluck": { kind: "poly", preset: "bell_pluck" },
  "poly.marimba": { kind: "poly", preset: "marimba" },
  "poly.plucked_string": { kind: "poly", preset: "plucked_string" },
  "poly.future_pluck": { kind: "poly", preset: "future_pluck" },
  "poly.glass_pluck": { kind: "poly", preset: "glass_pluck" },
  "poly.trance_pluck": { kind: "poly", preset: "trance_pluck" },
  "poly.pizzicato": { kind: "poly", preset: "pizzicato" },
  "poly.kalimba": { kind: "poly", preset: "kalimba" },
  "poly.polysynth_piano": { kind: "poly", preset: "polysynth_piano" },
  "poly.clavinet": { kind: "poly", preset: "clavinet" },
  "poly.fm_electric_piano": { kind: "poly", preset: "fm_electric_piano" },
  "poly.drawbar_organ": { kind: "poly", preset: "drawbar_organ" },
  "poly.juno_keys": { kind: "poly", preset: "juno_keys" },
  "poly.wurly": { kind: "poly", preset: "wurly" },
  "poly.vibraphone": { kind: "poly", preset: "vibraphone" },
  "poly.synth_brass": { kind: "poly", preset: "synth_brass" },
  "poly.brass_stab": { kind: "poly", preset: "brass_stab" },
  "poly.jump_brass": { kind: "poly", preset: "jump_brass" },
  "poly.rave_chord_stab": { kind: "poly", preset: "rave_chord_stab" },
  "poly.soft_horns": { kind: "poly", preset: "soft_horns" },
  "poly.fanfare": { kind: "poly", preset: "fanfare" },
  "poly.riser": { kind: "poly", preset: "riser" },
  "poly.downlifter": { kind: "poly", preset: "downlifter" },
  "poly.noise_sweep": { kind: "poly", preset: "noise_sweep" },
  "poly.laser_zap": { kind: "poly", preset: "laser_zap" },
  "poly.random_bleeps": { kind: "poly", preset: "random_bleeps" },
  "poly.wind": { kind: "poly", preset: "wind" },
  "poly.impact_boom": { kind: "poly", preset: "impact_boom" },
  "poly.siren": { kind: "poly", preset: "siren" },
  // The sound library's larger catalogue: more voices made from what the engine
  // has, each an instrument with its numbers set and, for some, effects on.
  "drums.808_boom": { kind: "drum_kit", preset: "808", knobs: { "kit.tune": -4, "kit.decay": 1.8, "kick.level": 1 } },
  "drums.909_punch": {
    kind: "drum_kit",
    preset: "909",
    knobs: { "drum_kit.snap": 0.6, "kit.decay": 0.8 },
    fx: {
      transient: { attack_gain: 8, sustain_gain: -4 },
      compressor: { threshold: -20, ratio: 4, makeup: 3 },
    },
  },
  "drums.trap_dark": {
    kind: "drum_kit",
    preset: "trap",
    knobs: { "kit.tune": -3, "drum_kit.tone": -0.5, "kit.decay": 1.3 },
  },
  "drums.lofi_tape": {
    kind: "drum_kit",
    preset: "lo_fi",
    knobs: { "kit.decay": 0.9 },
    fx: { tape: { drive: 8, wow: 6, flutter: 2, mix: 1 }, eq: { high_gain: -10, high_freq: 5000 } },
  },
  "drums.industrial": {
    kind: "drum_kit",
    preset: "techno",
    knobs: { "kit.tune": -5, "drum_kit.snap": 0.7 },
    fx: { drive: { amount: 20, output: -8 }, bitcrush: { bits: 9, rate: 24000, mix: 0.5 } },
  },
  "drums.synthwave": {
    kind: "drum_kit",
    preset: "808",
    knobs: { "kit.tune": 2, "kit.decay": 1.5, "snare.level": 1 },
    fx: { chorus: { mix: 0.3, rate: 0.5, depth: 3 }, widener: { width: 1.4 } },
  },
  "drums.jazz": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "drum_kit.tone": 0.3,
      "kick.level": 0.5,
      "snare.level": 0.6,
      "ride.level": 1,
      "closed_hat.level": 0.7,
      "kit.decay": 1.2,
      "drum_kit.snap": -0.3,
    },
  },
  "drums.rock": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "kick.level": 1,
      "snare.level": 1,
      "drum_kit.snap": 0.5,
      "drum_kit.tone": 0.2,
      "crash.level": 1,
      "kit.decay": 1.1,
    },
    fx: { compressor: { threshold: -18, ratio: 3, makeup: 2 } },
  },
  "drums.funk": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "kit.decay": 0.6,
      "drum_kit.snap": 0.4,
      "snare.level": 1,
      "kick.level": 0.9,
      "closed_hat.level": 0.7,
    },
    fx: { transient: { attack_gain: 5, sustain_gain: -6 } },
  },
  "drums.brushes": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "drum_kit.tone": -0.6,
      "snare.level": 0.5,
      "kick.level": 0.45,
      "drum_kit.snap": -0.7,
      "kit.decay": 1.3,
      "ride.level": 0.6,
    },
    fx: { eq: { high_gain: -8, high_freq: 6000 } },
  },
  "drums.samba": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "kick.level": 0.35,
      "kit.tune": -2,
      "snare.level": 0.4,
      "closed_hat.level": 0.5,
      "side_stick.level": 0.9,
    },
  },
  "drums.baiao": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: { "kick.level": 0.5, "snare.level": 0.5, "floor_tom.level": 1, "kit.tune": -1 },
  },
  "drums.maracatu": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "kit.tune": -5,
      "kit.decay": 1.6,
      "high_tom.level": 1,
      "mid_tom.level": 1,
      "floor_tom.level": 1,
      "kick.level": 0.6,
      "snare.level": 0.6,
      "ride.level": 0,
    },
  },
  "drums.bossa": {
    kind: "drum_kit",
    preset: "acoustic",
    knobs: {
      "snare.level": 0.2,
      "side_stick.level": 1,
      "kick.level": 0.5,
      "closed_hat.level": 0.6,
      "ride.level": 0.4,
      "drum_kit.tone": -0.4,
      "drum_kit.snap": -0.4,
    },
  },
  "piano.bright": { kind: "poly", preset: "polysynth_piano", knobs: { "poly.cutoff": 1.2, "poly.release": 0.7 } },
  "piano.soft": { kind: "poly", preset: "polysynth_piano", knobs: { "poly.cutoff": -1.5, "poly.release": 1.8 } },
  "piano.honky_tonk": {
    kind: "poly",
    preset: "polysynth_piano",
    knobs: { "poly.detune": 2, "poly.spread": 1.4, "poly.voices": 6 },
    fx: { chorus: { mix: 0.35, rate: 0.4, depth: 3 } },
  },
  "piano.lofi": {
    kind: "poly",
    preset: "polysynth_piano",
    knobs: { "poly.cutoff": -0.8 },
    fx: {
      tape: { drive: 8, wow: 12, flutter: 3, mix: 1 },
      bitcrush: { bits: 12, rate: 32000, mix: 0.35 },
      eq: { high_gain: -10, high_freq: 4500 },
    },
  },
  "piano.toy": {
    kind: "poly",
    preset: "polysynth_piano",
    knobs: { "poly.cutoff": 0.5, "poly.release": 0.5 },
    fx: { bitcrush: { bits: 6, rate: 12000, mix: 0.7 }, eq: { low_gain: -18, low_freq: 500 } },
  },
  "keys.rhodes": {
    kind: "fm",
    preset: "electric_piano",
    knobs: { "fm.brightness": 0.7, "fm.decay": 1.4 },
    fx: { chorus: { mix: 0.3, rate: 0.5, depth: 2.5 } },
  },
  "keys.suitcase": {
    kind: "fm",
    preset: "electric_piano",
    knobs: { "fm.brightness": 0.8, "fm.decay": 1.6 },
    fx: { autopan: { rate: 4.5, depth: 0.55 } },
  },
  "keys.dx": {
    kind: "fm",
    preset: "electric_piano",
    knobs: { "fm.brightness": 1.7, "fm.decay": 0.55, "fm.release": 0.6 },
  },
  "keys.stage": {
    kind: "fm",
    preset: "electric_piano",
    knobs: { "fm.brightness": 1.25, "fm.decay": 1.1 },
    fx: { chorus: { mix: 0.45, rate: 0.7, depth: 3 }, compressor: { threshold: -20, ratio: 3, makeup: 2 } },
  },
  "keys.wurly_tremolo": { kind: "poly", preset: "wurly", fx: { tremolo: { rate: 5.8, depth: 0.4 } } },
  "keys.clav_phaser": {
    kind: "poly",
    preset: "clavinet",
    fx: { phaser: { mix: 0.6, rate: 0.3, depth: 3, center: 900, feedback: 0.5 } },
  },
  "organ.gospel": { kind: "organ", preset: "gospel" },
  "organ.full": { kind: "organ", preset: "full" },
  "organ.ballad": { kind: "organ", preset: "ballad" },
  "organ.rock": {
    kind: "organ",
    preset: "full",
    knobs: { "organ.rotary": 2, "organ.percussion": 0 },
    fx: { drive: { amount: 14, output: -8 } },
  },
  "organ.principal": {
    kind: "organ",
    preset: "jazz",
    knobs: {
      "organ.drawbar_16": 0,
      "organ.drawbar_5_1_3": 0,
      "organ.drawbar_8": 8,
      "organ.drawbar_4": 8,
      "organ.drawbar_2": 6,
      "organ.drawbar_1_1_3": 3,
      "organ.percussion": 0,
      "organ.rotary": 0,
      "organ.click": 0.1,
    },
  },
  "keys.virginal": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: {
      "plucked.brightness": 5200,
      "plucked.position": 0.5,
      "plucked.decay": 1.1,
      "plucked.tone": 12000,
    },
  },
  "keys.accordion": {
    kind: "organ",
    preset: "jazz",
    knobs: {
      "organ.drawbar_16": 3,
      "organ.drawbar_5_1_3": 0,
      "organ.drawbar_8": 8,
      "organ.drawbar_4": 6,
      "organ.drawbar_2": 4,
      "organ.percussion": 0,
      "organ.rotary": 0,
      "organ.click": 0.05,
    },
    fx: { chorus: { mix: 0.5, rate: 0.2, depth: 1.2, voices: 2 } },
  },
  "keys.musette": {
    kind: "organ",
    preset: "jazz",
    knobs: {
      "organ.drawbar_16": 0,
      "organ.drawbar_5_1_3": 0,
      "organ.drawbar_8": 8,
      "organ.drawbar_4": 8,
      "organ.drawbar_2": 5,
      "organ.percussion": 0,
      "organ.rotary": 0,
      "organ.click": 0.05,
    },
    fx: { chorus: { mix: 0.7, rate: 0.15, depth: 4, voices: 3 } },
  },
  "keys.harmonium": {
    kind: "organ",
    preset: "jazz",
    knobs: {
      "organ.drawbar_16": 0,
      "organ.drawbar_5_1_3": 0,
      "organ.drawbar_8": 8,
      "organ.drawbar_4": 4,
      "organ.drawbar_2_2_3": 3,
      "organ.drawbar_2": 5,
      "organ.percussion": 0,
      "organ.rotary": 0,
      "organ.click": 0.05,
    },
    fx: { eq: { high_gain: -8, high_freq: 4500 } },
  },
  "mallets.soft_marimba": {
    kind: "mallet",
    preset: "marimba",
    knobs: { "mallet.hardness": 0.5, "mallet.decay": 1.3, "mallet.position": 0.3 },
  },
  "mallets.hard_xylophone": {
    kind: "mallet",
    preset: "xylophone",
    knobs: { "mallet.hardness": 2.5, "mallet.decay": 0.7 },
  },
  "mallets.motor_vibes": {
    kind: "mallet",
    preset: "vibraphone",
    knobs: { "mallet.motor": 5.5, "mallet.decay": 1.5 },
  },
  "mallets.dry_vibes": {
    kind: "mallet",
    preset: "vibraphone",
    knobs: { "mallet.motor": 0, "mallet.decay": 0.4, "mallet.hardness": 1.5 },
  },
  "mallets.music_box": {
    kind: "mallet",
    preset: "glockenspiel",
    knobs: { "mallet.hardness": 1.8, "mallet.decay": 0.8, "mallet.position": 0.2 },
  },
  "mallets.mbira": {
    kind: "mallet",
    preset: "kalimba",
    knobs: { "mallet.hardness": 1.4, "mallet.decay": 1.6, "mallet.position": 0.3 },
    fx: { drive: { amount: 6, output: -3, mix: 0.25 } },
  },
  "mallets.balafon": {
    kind: "mallet",
    preset: "xylophone",
    knobs: { "mallet.hardness": 0.8, "mallet.decay": 0.5, "mallet.position": 0.3 },
    fx: { drive: { amount: 9, output: -4, mix: 0.35 } },
  },
  "mallets.gamelan": {
    kind: "mallet",
    preset: "vibraphone",
    knobs: { "mallet.motor": 0, "mallet.hardness": 1.6, "mallet.decay": 3, "mallet.position": 0.5 },
    fx: { chorus: { mix: 0.5, rate: 0.3, depth: 2, voices: 2 } },
  },
  "mallets.crystal": {
    kind: "mallet",
    preset: "celesta",
    knobs: { "mallet.hardness": 2, "mallet.decay": 2.5 },
    fx: { chorus: { mix: 0.3, rate: 0.4, depth: 2 } },
  },
  "bells.church": {
    kind: "mallet",
    preset: "tubular_bells",
    knobs: { "mallet.hardness": 0.6, "mallet.decay": 3, "mallet.position": 0.3 },
  },
  "bells.hand": {
    kind: "mallet",
    preset: "glockenspiel",
    knobs: { "mallet.hardness": 0.7, "mallet.decay": 2.2, "mallet.position": 0.5 },
  },
  "bells.glass": { kind: "fm", preset: "tubular_bell", knobs: { "fm.brightness": 1.8, "fm.decay": 0.6 } },
  "bells.gong": {
    kind: "fm",
    preset: "tubular_bell",
    knobs: { "fm.brightness": 0.3, "fm.decay": 4, "fm.release": 4 },
  },
  "bells.crotales": {
    kind: "fm",
    preset: "tubular_bell",
    knobs: { "fm.brightness": 2, "fm.decay": 0.4 },
    fx: { eq: { low_gain: -18, low_freq: 900 } },
  },
  "bells.chimes": {
    kind: "mallet",
    preset: "glockenspiel",
    knobs: { "mallet.hardness": 2.5, "mallet.decay": 3, "mallet.position": 0.15 },
    fx: { autopan: { rate: 0.7, depth: 0.7 } },
  },
  "guitar.muted": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.decay": 0.35, "plucked.brightness": 1400, "plucked.tone": 3500 },
  },
  "guitar.jazz": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 900, "plucked.tone": 3500, "plucked.position": 0.35, "plucked.decay": 2.2 },
    fx: { chorus: { mix: 0.2, rate: 0.6, depth: 2 } },
  },
  "guitar.twelve": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 3600, "plucked.decay": 3.5 },
    fx: { chorus: { mix: 0.55, rate: 0.35, depth: 4, voices: 2 } },
  },
  "guitar.flamenco": {
    kind: "plucked",
    preset: "nylon_guitar",
    knobs: { "plucked.brightness": 4800, "plucked.decay": 1.2, "plucked.position": 0.1, "plucked.tone": 9000 },
    fx: { transient: { attack_gain: 6, sustain_gain: -2 } },
  },
  "guitar.country": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 4200, "plucked.position": 0.1, "plucked.decay": 2 },
  },
  "guitar.clean": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 2400, "plucked.decay": 4 },
    fx: { chorus: { mix: 0.45, rate: 0.7, depth: 3 } },
  },
  "guitar.crunch": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 3000, "plucked.decay": 6 },
    fx: { drive: { amount: 16, output: -9 }, eq: { high_gain: -8, high_freq: 5500 } },
  },
  "guitar.lead": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 3500, "plucked.decay": 12 },
    fx: { drive: { amount: 26, output: -12 } },
  },
  "guitar.cavaquinho": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: {
      "plucked.brightness": 5200,
      "plucked.position": 0.12,
      "plucked.decay": 0.8,
      "plucked.tone": 9500,
    },
  },
  "guitar.viola_caipira": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 3400, "plucked.decay": 2.5 },
    fx: { chorus: { mix: 0.5, rate: 0.25, depth: 3, voices: 2 } },
  },
  "guitar.ukulele": {
    kind: "plucked",
    preset: "nylon_guitar",
    knobs: { "plucked.brightness": 3200, "plucked.position": 0.2, "plucked.decay": 0.9, "plucked.tone": 7500 },
  },
  "guitar.banjo": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: {
      "plucked.brightness": 6500,
      "plucked.position": 0.07,
      "plucked.decay": 0.6,
      "plucked.tone": 12000,
    },
    fx: { eq: { low_gain: -10, low_freq: 250 } },
  },
  "guitar.mandolin": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 5000, "plucked.position": 0.1, "plucked.decay": 1 },
    fx: { tremolo: { rate: 11, depth: 0.55 } },
  },
  "world.oud": {
    kind: "plucked",
    preset: "nylon_guitar",
    knobs: {
      "plucked.brightness": 1900,
      "plucked.position": 0.32,
      "plucked.decay": 1.4,
      "plucked.tone": 5000,
    },
  },
  "world.koto": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: {
      "plucked.brightness": 5500,
      "plucked.position": 0.05,
      "plucked.decay": 2.2,
      "plucked.tone": 11000,
    },
  },
  "world.shamisen": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: {
      "plucked.brightness": 7000,
      "plucked.position": 0.03,
      "plucked.decay": 0.5,
      "plucked.tone": 12000,
    },
    fx: { drive: { amount: 6, output: -3, mix: 0.4 }, transient: { attack_gain: 6 } },
  },
  "world.sitar": {
    kind: "plucked",
    preset: "steel_guitar",
    knobs: { "plucked.brightness": 6000, "plucked.position": 0.02, "plucked.decay": 5, "plucked.tone": 15000 },
    fx: { drive: { amount: 14, output: -8 }, chorus: { mix: 0.4, rate: 0.3, depth: 4, voices: 2 } },
  },
  "strings.violin_tasto": {
    kind: "bowed",
    preset: "violin",
    knobs: { "bowed.position": 0.35, "bowed.pressure": 0.3, "bowed.tone": 3500 },
  },
  "strings.violin_ponticello": {
    kind: "bowed",
    preset: "violin",
    knobs: { "bowed.position": 0.03, "bowed.pressure": 0.85, "bowed.tone": 14000, "bowed.vibrato": 0 },
  },
  "strings.violin_legato": {
    kind: "bowed",
    preset: "violin",
    knobs: { "bowed.legato": 1, "bowed.portamento": 0.25, "bowed.vibrato": 45, "bowed.attack": 0.12 },
  },
  "strings.violin_spiccato": {
    kind: "bowed",
    preset: "violin",
    knobs: { "bowed.attack": 0.02, "bowed.release": 0.1, "bowed.vibrato": 0, "bowed.pressure": 0.7 },
  },
  "strings.rabeca": {
    kind: "bowed",
    preset: "violin",
    knobs: {
      "bowed.position": 0.05,
      "bowed.pressure": 0.8,
      "bowed.vibrato": 6,
      "bowed.tone": 5200,
      "bowed.attack": 0.03,
    },
  },
  "strings.viola_warm": {
    kind: "bowed",
    preset: "viola",
    knobs: { "bowed.tone": 3800, "bowed.vibrato": 30, "bowed.attack": 0.1 },
  },
  "strings.cello_warm": {
    kind: "bowed",
    preset: "cello",
    knobs: { "bowed.tone": 3500, "bowed.vibrato": 28, "bowed.pressure": 0.45 },
  },
  "strings.cello_spiccato": {
    kind: "bowed",
    preset: "cello",
    knobs: { "bowed.attack": 0.02, "bowed.release": 0.1, "bowed.vibrato": 0 },
  },
  "strings.bass_slow": {
    kind: "bowed",
    preset: "double_bass",
    knobs: { "bowed.attack": 0.25, "bowed.release": 0.6, "bowed.tone": 3500 },
  },
  "strings.section_swell": {
    kind: "bowed",
    preset: "string_section",
    knobs: { "bowed.attack": 0.6, "bowed.release": 1.2, "bowed.vibrato": 30 },
  },
  "strings.section_tremolo": { kind: "bowed", preset: "string_section", fx: { tremolo: { rate: 9.5, depth: 0.6 } } },
  "strings.section_staccato": {
    kind: "bowed",
    preset: "string_section",
    knobs: { "bowed.attack": 0.02, "bowed.release": 0.1, "bowed.vibrato": 0 },
  },
  "strings.section_wide": {
    kind: "bowed",
    preset: "string_section",
    knobs: { "bowed.tone": 12000, "bowed.pressure": 0.65, "bowed.position": 0.06 },
    fx: { widener: { width: 1.8 }, chorus: { mix: 0.25, rate: 0.3, depth: 2 } },
  },
  "bass.pick": {
    kind: "plucked",
    preset: "finger_bass",
    knobs: { "plucked.brightness": 4200, "plucked.decay": 2, "plucked.position": 0.3 },
  },
  "bass.fretless": {
    kind: "plucked",
    preset: "finger_bass",
    knobs: { "plucked.brightness": 1500, "plucked.decay": 3.5, "plucked.tone": 3500 },
    fx: { chorus: { mix: 0.2, rate: 0.5, depth: 1.5 } },
  },
  "bass.muted": {
    kind: "plucked",
    preset: "finger_bass",
    knobs: { "plucked.decay": 0.7, "plucked.brightness": 1200 },
    fx: { compressor: { threshold: -40, ratio: 1.5, makeup: 10 } },
  },
  "bass.slap_bright": {
    kind: "plucked",
    preset: "slap_bass",
    knobs: { "plucked.brightness": 5200, "plucked.tone": 12000, "plucked.decay": 2 },
  },
  "bass.dub": {
    kind: "kick_bass",
    knobs: { "kick_bass.decay": 6, "kick_bass.sweep": 3, "kick_bass.drive": 0.2, "kick_bass.glide": 0.15 },
    fx: { eq: { high_gain: -14, high_freq: 600 } },
  },
  "bass.808_boom": {
    kind: "kick_bass",
    knobs: {
      "kick_bass.decay": 8,
      "kick_bass.sweep": 20,
      "kick_bass.tune": -5,
      "kick_bass.drive": 0.5,
      "kick_bass.click": 0.1,
    },
  },
  "bass.808_dirty": {
    kind: "kick_bass",
    knobs: { "kick_bass.drive": 0.8, "kick_bass.decay": 3 },
    fx: { drive: { amount: 12, output: -14 } },
  },
  "bass.sub": {
    kind: "synth",
    knobs: {
      "synth.wave": 3,
      "synth.cutoff": 300,
      "synth.sub": 0,
      "synth.detune": 0,
      "synth.attack": 0.01,
      "synth.release": 0.15,
      "synth.sustain": 0.9,
      "synth.env_amount": 0,
    },
  },
  "bass.squelch": { kind: "acid", preset: "squelch" },
  "bass.acid_square": { kind: "acid", preset: "square" },
  "bass.acid_wet": {
    kind: "acid",
    preset: "classic",
    knobs: {
      "acid.cutoff": 200,
      "acid.resonance": 0.9,
      "acid.env_mod": 0.85,
      "acid.decay": 0.25,
      "acid.drive": 12,
    },
  },
  "bass.pulse": {
    kind: "synth",
    knobs: {
      "synth.wave": 1,
      "synth.cutoff": 700,
      "synth.resonance": 0.3,
      "synth.env_amount": 3,
      "synth.filter_decay": 0.2,
      "synth.sustain": 0.5,
      "synth.sub": 0.4,
    },
  },
  "bass.growl": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 18,
      "synth.cutoff": 450,
      "synth.resonance": 0.55,
      "synth.env_amount": 4.5,
      "synth.filter_decay": 0.4,
      "synth.sub": 0.5,
    },
  },
  "bass.house": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.cutoff": 350,
      "synth.env_amount": 5,
      "synth.filter_decay": 0.12,
      "synth.sustain": 0.35,
      "synth.decay": 0.2,
      "synth.sub": 0.3,
    },
  },
  "bass.fm": { kind: "fm", preset: "fm_bass" },
  "bass.fm_hard": {
    kind: "fm",
    preset: "fm_bass",
    knobs: { "fm.brightness": 2, "fm.decay": 0.35, "fm.release": 0.4 },
    fx: { drive: { amount: 10, output: -6, mix: 0.5 } },
  },
  "flute.breathy": {
    kind: "wind",
    preset: "flute",
    knobs: { "wind.noise": 0.8, "wind.attack": 0.1, "wind.vibrato": 4 },
  },
  "flute.pan": {
    kind: "wind",
    preset: "flute",
    knobs: { "wind.noise": 0.9, "wind.vibrato": 0, "wind.tone": 4500, "wind.attack": 0.08, "wind.legato": 0 },
  },
  "flute.pife": {
    kind: "wind",
    preset: "flute",
    knobs: {
      "wind.noise": 0.55,
      "wind.vibrato": 0,
      "wind.tone": 11000,
      "wind.attack": 0.02,
      "wind.legato": 0,
    },
  },
  "flute.shakuhachi": {
    kind: "wind",
    preset: "flute",
    knobs: {
      "wind.noise": 0.85,
      "wind.tone": 3500,
      "wind.attack": 0.09,
      "wind.portamento": 0.35,
      "wind.vibrato": 12,
    },
  },
  "flute.bansuri": {
    kind: "wind",
    preset: "flute",
    knobs: {
      "wind.noise": 0.5,
      "wind.tone": 3000,
      "wind.vibrato": 14,
      "wind.portamento": 0.25,
      "wind.attack": 0.07,
    },
  },
  "flute.piccolo": {
    kind: "wind",
    preset: "flute",
    knobs: { "wind.tone": 16000, "wind.noise": 0.2, "wind.vibrato": 3, "wind.attack": 0.025 },
  },
  "flute.ocarina": {
    kind: "wind",
    preset: "flute",
    knobs: { "wind.noise": 0.08, "wind.tone": 1800, "wind.vibrato": 0, "wind.attack": 0.04 },
  },
  "clarinet.chalumeau": { kind: "wind", preset: "clarinet", knobs: { "wind.tone": 2200, "wind.noise": 0.2 } },
  "clarinet.klezmer": {
    kind: "wind",
    preset: "clarinet",
    knobs: { "wind.vibrato": 35, "wind.portamento": 0.3, "wind.noise": 0.4, "wind.attack": 0.03 },
  },
  "sax.smooth": {
    kind: "wind",
    preset: "saxophone",
    knobs: { "wind.noise": 0.2, "wind.vibrato": 22, "wind.tone": 4800, "wind.attack": 0.07 },
  },
  "sax.growl": {
    kind: "wind",
    preset: "saxophone",
    knobs: { "wind.noise": 0.75, "wind.tone": 12000, "wind.attack": 0.02 },
    fx: { drive: { amount: 12, output: -6 } },
  },
  "sax.breathy": {
    kind: "wind",
    preset: "saxophone",
    knobs: { "wind.noise": 0.9, "wind.vibrato": 6, "wind.tone": 6000, "wind.attack": 0.08 },
  },
  "trumpet.muted": {
    kind: "wind",
    preset: "trumpet",
    knobs: { "wind.tone": 2300, "wind.noise": 0.2 },
    fx: { eq: { mid_gain: 7, mid_freq: 1800, mid_q: 1.5 } },
  },
  "trumpet.flugel": {
    kind: "wind",
    preset: "trumpet",
    knobs: { "wind.tone": 4200, "wind.vibrato": 12, "wind.attack": 0.07, "wind.noise": 0.2 },
  },
  "trumpet.mariachi": {
    kind: "wind",
    preset: "trumpet",
    knobs: { "wind.tone": 14000, "wind.vibrato": 25, "wind.attack": 0.03, "wind.portamento": 0.15 },
  },
  "trombone.soft": {
    kind: "wind",
    preset: "trombone",
    knobs: { "wind.tone": 3200, "wind.attack": 0.1, "wind.noise": 0.2 },
  },
  "trombone.growl": {
    kind: "wind",
    preset: "trombone",
    knobs: { "wind.noise": 0.7, "wind.vibrato": 20, "wind.tone": 9000 },
    fx: { drive: { amount: 10, output: -5 } },
  },
  "choir.eh": { kind: "choir", preset: "aah_choir", knobs: { "choir.vowel": 1 } },
  "choir.ee": { kind: "choir", preset: "aah_choir", knobs: { "choir.vowel": 2 } },
  "choir.oh": { kind: "choir", preset: "aah_choir", knobs: { "choir.vowel": 3 } },
  "choir.uu": { kind: "choir", preset: "aah_choir", knobs: { "choir.vowel": 4 } },
  "choir.soft": {
    kind: "choir",
    preset: "aah_choir",
    knobs: { "choir.attack": 0.5, "choir.breathiness": 0.5, "choir.brightness": 2500, "choir.vibrato": 12 },
  },
  "choir.whisper": {
    kind: "choir",
    preset: "aah_choir",
    knobs: { "choir.breathiness": 1, "choir.vibrato": 0, "choir.brightness": 6000 },
  },
  "choir.swell": {
    kind: "choir",
    preset: "aah_choir",
    knobs: { "choir.attack": 1.2, "choir.release": 1.5, "choir.vibrato": 35 },
  },
  "voice.hum": {
    kind: "choir",
    preset: "solo_voice",
    knobs: { "choir.vowel": 4, "choir.breathiness": 0.1, "choir.brightness": 1800, "choir.attack": 0.12 },
  },
  "voice.opera": {
    kind: "choir",
    preset: "solo_voice",
    knobs: { "choir.vibrato": 80, "choir.brightness": 7000, "choir.attack": 0.2 },
  },
  "voice.chop": {
    kind: "choir",
    preset: "solo_voice",
    knobs: { "choir.attack": 0.005, "choir.release": 0.08, "choir.vowel": 3, "choir.legato": 0 },
  },
  "voice.robot": {
    kind: "choir",
    preset: "solo_voice",
    knobs: { "choir.vibrato": 0, "choir.breathiness": 0.05 },
    fx: { ringmod: { frequency: 120, mix: 0.5 } },
  },
  "lead.fat_saw": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 25,
      "synth.cutoff": 3500,
      "synth.resonance": 0.4,
      "synth.sub": 0.3,
    },
    fx: { chorus: { mix: 0.3, rate: 0.6, depth: 2.5 } },
  },
  "lead.soft": {
    kind: "synth",
    knobs: {
      "synth.wave": 2,
      "synth.cutoff": 3000,
      "synth.attack": 0.03,
      "synth.sustain": 0.8,
      "synth.release": 0.25,
      "synth.detune": 7,
    },
    fx: { chorus: { mix: 0.25 } },
  },
  "lead.theremin": {
    kind: "synth",
    knobs: {
      "synth.wave": 3,
      "synth.cutoff": 8000,
      "synth.sub": 0,
      "synth.detune": 0,
      "synth.attack": 0.12,
      "synth.sustain": 1,
      "synth.release": 0.3,
    },
    fx: { tremolo: { rate: 6, depth: 0.25 } },
  },
  "lead.80s": { kind: "poly", preset: "digital_lead", fx: { chorus: { mix: 0.5, rate: 0.6, depth: 3 } } },
  "lead.glide": {
    kind: "poly",
    preset: "mono_saw_lead",
    knobs: { "poly.voices": 1, "poly.detune": 1.5 },
    fx: { phaser: { mix: 0.3, rate: 0.2, depth: 2 } },
  },
  "lead.bit": { kind: "poly", preset: "chiptune", fx: { bitcrush: { bits: 6, rate: 16000, mix: 0.6 } } },
  "lead.scream": {
    kind: "poly",
    preset: "sync_lead",
    knobs: { "poly.cutoff": 1, "poly.resonance": 0.5 },
    fx: { drive: { amount: 12, output: -8 } },
  },
  "lead.pwm": { kind: "poly", preset: "pwm_pad", knobs: { "poly.attack": 0.1, "poly.release": 0.4 } },
  "lead.pluck_lead": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.decay": 0.3,
      "synth.sustain": 0.25,
      "synth.cutoff": 2500,
      "synth.env_amount": 2,
    },
  },
  "lead.flute_synth": {
    kind: "synth",
    knobs: {
      "synth.wave": 2,
      "synth.cutoff": 2200,
      "synth.attack": 0.06,
      "synth.sustain": 0.9,
      "synth.sub": 0,
      "synth.detune": 5,
    },
    fx: { chorus: { mix: 0.25, rate: 0.5, depth: 2 } },
  },
  "pad.warm_slow": {
    kind: "poly",
    preset: "warm_analog_pad",
    knobs: { "poly.attack": 3, "poly.release": 3 },
    fx: { chorus: { mix: 0.3, rate: 0.3, depth: 3 } },
  },
  "pad.glass_slow": { kind: "poly", preset: "glass_pad", knobs: { "poly.attack": 2.5, "poly.release": 3 } },
  "pad.dark_sine": {
    kind: "poly",
    preset: "soft_sine_pad",
    knobs: { "poly.cutoff": -1.5, "poly.attack": 2, "poly.release": 4 },
  },
  "pad.analog_wide": {
    kind: "synth",
    knobs: {
      "synth.wave": 0,
      "synth.detune": 22,
      "synth.cutoff": 1400,
      "synth.attack": 0.5,
      "synth.sustain": 0.85,
      "synth.release": 1.5,
      "synth.env_amount": 0.8,
    },
    fx: { widener: { width: 1.6 }, chorus: { mix: 0.35, rate: 0.3, depth: 3 } },
  },
  "pad.ensemble": {
    kind: "poly",
    preset: "string_machine",
    fx: {
      phaser: { mix: 0.45, rate: 0.4, depth: 3, feedback: 0.4 },
      chorus: { mix: 0.3, rate: 0.5, depth: 2 },
    },
  },
  "pad.vocal": { kind: "poly", preset: "formant_pad", fx: { formant: { vowel: 3, mix: 0.5 } } },
  "pad.tape": {
    kind: "poly",
    preset: "soft_sine_pad",
    fx: { tape: { drive: 10, wow: 10, flutter: 3, mix: 1 }, eq: { high_gain: -10, high_freq: 3500 } },
  },
  "pad.space": {
    kind: "poly",
    preset: "evolving_spectra",
    knobs: { "poly.attack": 2, "poly.release": 5 },
    fx: { widener: { width: 1.7 } },
  },
  "pad.choir_dream": {
    kind: "poly",
    preset: "choir_pad",
    knobs: { "poly.attack": 2 },
    fx: { chorus: { mix: 0.4, rate: 0.25, depth: 3 } },
  },
  "pad.sweep_slow": {
    kind: "poly",
    preset: "sweep_pad",
    knobs: { "poly.attack": 2.5 },
    fx: { phaser: { mix: 0.5, rate: 0.15, depth: 4 } },
  },
  "pad.pulse_soft": {
    kind: "synth",
    knobs: {
      "synth.wave": 1,
      "synth.detune": 14,
      "synth.cutoff": 1100,
      "synth.attack": 0.35,
      "synth.sustain": 0.8,
      "synth.release": 1.2,
      "synth.resonance": 0.15,
    },
  },
  "pluck.soft": {
    kind: "synth",
    knobs: {
      "synth.wave": 2,
      "synth.cutoff": 1800,
      "synth.decay": 0.4,
      "synth.sustain": 0,
      "synth.release": 0.4,
      "synth.env_amount": 1.5,
    },
  },
  "pluck.edm": {
    kind: "poly",
    preset: "future_pluck",
    knobs: { "poly.cutoff": 1, "poly.detune": 1.6 },
    fx: { widener: { width: 1.5 } },
  },
  "pluck.harp": {
    kind: "poly",
    preset: "plucked_string",
    knobs: { "poly.release": 2, "poly.cutoff": 0.5 },
    fx: { chorus: { mix: 0.2 } },
  },
  "pluck.dream": {
    kind: "poly",
    preset: "bell_pluck",
    knobs: { "poly.release": 2 },
    fx: { chorus: { mix: 0.4, rate: 0.3, depth: 3 } },
  },
  "pluck.crystal": {
    kind: "poly",
    preset: "glass_pluck",
    knobs: { "poly.release": 3, "poly.cutoff": -1.5 },
    fx: { autopan: { rate: 0.4, depth: 0.5 } },
  },
  "pluck.chip": {
    kind: "synth",
    knobs: { "synth.wave": 1, "synth.decay": 0.15, "synth.sustain": 0, "synth.cutoff": 6000 },
    fx: { bitcrush: { bits: 7, rate: 22050, mix: 0.5 } },
  },
  "brass.fat": { kind: "poly", preset: "synth_brass", knobs: { "poly.detune": 1.6, "poly.cutoff": 0.4 } },
  "brass.wide": {
    kind: "poly",
    preset: "soft_horns",
    fx: { widener: { width: 1.6 }, chorus: { mix: 0.25, rate: 0.4, depth: 2 } },
  },
  "brass.house_stab": {
    kind: "poly",
    preset: "rave_chord_stab",
    knobs: { "poly.release": 0.5, "poly.cutoff": -1.2, "poly.detune": 1.8 },
    fx: { compressor: { threshold: -18, ratio: 4, makeup: 2 } },
  },
  "brass.mellow": { kind: "poly", preset: "soft_horns", knobs: { "poly.cutoff": -1, "poly.attack": 1.5 } },
  "fx.storm": {
    kind: "poly",
    preset: "wind",
    knobs: { "poly.cutoff": -1 },
    fx: { eq: { high_gain: -12, high_freq: 2500 } },
  },
  "fx.riser_short": { kind: "poly", preset: "riser", knobs: { "poly.attack": 0.3 } },
  "fx.zap_echo": { kind: "poly", preset: "laser_zap", fx: { phaser: { mix: 0.5, rate: 2, depth: 4 } } },
  "fx.sub_drop": { kind: "poly", preset: "impact_boom", knobs: { "poly.cutoff": -2, "poly.release": 3 } },
  "fx.static": {
    kind: "poly",
    preset: "noise_sweep",
    fx: { bitcrush: { bits: 5, rate: 10000, mix: 0.6 }, eq: { low_gain: -20, low_freq: 400 } },
  },
};

/** Decibels added to the master gain written in the piece (0 when none). */
const MB_LIFT = 5;

/** Whether Manguebyte plays a voice, for the Sounds panel's badge. */
export function playsOnManguebyte(code: string, sampled: boolean): boolean {
  return sampled || code in MB_VOICES;
}

/** The kinds that play drums by the drum map, not notes. */
const KIT_KINDS = new Set<Instrument>(["drums", "sampler_kit", "analog_kit", "drum_kit"]);

/** The effects a part's chain may name, as Manguebyte has them. The reverb
 * of a chain is Manguebyte's shared one on the master bus, which the part's
 * `reverb.mix` sends to, as the stand-in's reverb is. */
const MB_EFFECTS = new Set([
  "highpass",
  "lowpass",
  "eq",
  "drive",
  "tube",
  "bitcrush",
  "compressor",
  "chorus",
  "flanger",
  "phaser",
  "tremolo",
  "autopan",
  "delay",
  // Revision 1 of Manguebyte's engine.
  "formant",
  "tape",
  "ringmod",
  "freqshift",
  "transient",
  "multiband",
  "widener",
  "granular",
]);

/** The tube: Manguebyte's drive with its tube curve (shape 4, a tanh
 * biased so the positive half flattens sooner and the wave gains even
 * harmonics), a moderate gain and the level brought back down. Its numbers
 * are the drive's under other names. */
const TUBE = { shape: 4, amount: 8, output: -4, mix: 1 };
const TUBE_PARAMS: Record<string, string> = {
  "tube.drive": "drive.amount",
  "tube.output": "drive.output",
  "tube.mix": "drive.mix",
};

const mtof = (n: number) => 440 * Math.pow(2, (n - 69) / 12);

/** Each voice's level, measured in the browser so that one line of any
 * voice peaks near the same height (about 0.3 at mf). The recorded voices
 * with dynamic layers play their mf layer here, and make up for how far
 * under full scale its recordings peak. */
const VOICE_GAIN: Record<string, number> = {
  "bass.slap": 0.3,
  "bass.808": 0.5,
  "bass.finger": 0.85,
  "bass.synth": 1.4,
  "mallets.vibraphone": 2,
  "mallets.marimba": 1.6,
  "mallets.xylophone": 1.15,
  "piano.grand": 1.2,
  "piano.upright": 3.2,
  "organ.pipe": 1.8,
  "sax.tenor": 1.8,
  harp: 1.55,
  "bells.tubular": 1.9,
  harmonica: 1.65,
  "recorder.alto": 1.3,
  "keys.harpsichord": 1.3,
  "keys.organ": 1.6,
  "keys.bell": 1.3,
  "synth.brass": 3.5,
  "synth.saw": 2,
  "synth.square": 2,
  "synth.strings": 2.5,
  "synth.supersaw": 2.7,
  "synth.pad": 2,
  "synth.lead": 1.8,
};

/** What a sampled voice plays when its recordings could not be downloaded. */
const STAND_IN: Record<string, string> = {
  "drums.acoustic": "drums.kit",
  "drums.alesson": "drums.kit",
  "piano.grand": "keys.epiano",
  "piano.upright": "keys.epiano",
  "keys.harpsichord": "guitar.steel",
  "organ.pipe": "keys.organ",
  harp: "guitar.nylon",
  "mallets.marimba": "keys.bell",
  "mallets.vibraphone": "keys.bell",
  "mallets.xylophone": "keys.bell",
  "mallets.glockenspiel": "keys.bell",
  "mallets.kalimba": "keys.bell",
  "bells.tubular": "keys.bell",
  "sax.tenor": "synth.brass",
  harmonica: "synth.lead",
  "recorder.alto": "synth.sine",
  // What the stand-in plays for Manguebyte's newer voices, when it cannot run.
  "drums.909": "drums.kit",
  "drums.606": "drums.kit",
  "drums.cr78": "drums.kit",
  "drums.trap": "drums.808",
  "drums.techno": "drums.kit",
  "drums.house": "drums.kit",
  "drums.dnb": "drums.kit",
  "drums.lofi": "drums.kit",
  "drums.modeled": "drums.kit",
  "mallets.celesta": "keys.bell",
  "mallets.steelpan": "keys.bell",
  "strings.violin": "synth.strings",
  "strings.viola": "synth.strings",
  "strings.cello": "synth.strings",
  "strings.bass": "bass.finger",
  "strings.section": "synth.strings",
  "strings.violin_pizz": "synth.pluck",
  "strings.cello_pizz": "synth.pluck",
  "strings.bass_pizz": "bass.finger",
  "flute": "synth.sine",
  "clarinet": "synth.square",
  "sax": "synth.brass",
  "trumpet": "synth.brass",
  "trombone": "synth.brass",
  "choir.aah": "synth.pad",
  "choir.ooh": "synth.pad",
  "voice.solo": "synth.sine",
  "poly.moog_bass": "bass.synth",
  "poly.reese": "bass.synth",
  "poly.wobble_bass": "bass.synth",
  "poly.deep_sub": "bass.808",
  "poly.fm_growl": "bass.synth",
  "poly.house_organ_bass": "bass.synth",
  "poly.acid_line": "bass.acid",
  "poly.garage_square": "bass.synth",
  "poly.wavetable_growl": "bass.synth",
  "poly.synthpop_bass": "bass.synth",
  "poly.funk_bass": "bass.synth",
  "poly.808_glide": "bass.808",
  "poly.rolling_bass": "bass.synth",
  "poly.rubber_bass": "bass.synth",
  "poly.talking_bass": "bass.synth",
  "poly.trance_supersaw": "synth.supersaw",
  "poly.square_lead": "synth.square",
  "poly.sync_lead": "synth.lead",
  "poly.chiptune": "synth.square",
  "poly.hoover": "synth.supersaw",
  "poly.mono_saw_lead": "synth.lead",
  "poly.whistle_lead": "synth.sine",
  "poly.digital_lead": "synth.lead",
  "poly.talking_lead": "synth.lead",
  "poly.screamer": "synth.lead",
  "poly.future_lead": "synth.lead",
  "poly.warm_analog_pad": "synth.pad",
  "poly.string_machine": "synth.strings",
  "poly.glass_pad": "synth.pad",
  "poly.dark_drone": "synth.pad",
  "poly.choir_pad": "synth.pad",
  "poly.formant_pad": "synth.pad",
  "poly.pwm_pad": "synth.pad",
  "poly.shimmer_pad": "synth.pad",
  "poly.evolving_spectra": "synth.pad",
  "poly.soft_sine_pad": "synth.pad",
  "poly.comb_wash": "synth.pad",
  "poly.sweep_pad": "synth.pad",
  "poly.house_pluck": "synth.pluck",
  "poly.bell_pluck": "synth.pluck",
  "poly.marimba": "synth.pluck",
  "poly.plucked_string": "synth.pluck",
  "poly.future_pluck": "synth.pluck",
  "poly.glass_pluck": "synth.pluck",
  "poly.trance_pluck": "synth.pluck",
  "poly.pizzicato": "synth.pluck",
  "poly.kalimba": "synth.pluck",
  "poly.polysynth_piano": "keys.epiano",
  "poly.clavinet": "keys.epiano",
  "poly.fm_electric_piano": "keys.epiano",
  "poly.drawbar_organ": "keys.organ",
  "poly.juno_keys": "keys.epiano",
  "poly.wurly": "keys.epiano",
  "poly.vibraphone": "keys.bell",
  "poly.synth_brass": "synth.brass",
  "poly.brass_stab": "synth.brass",
  "poly.jump_brass": "synth.brass",
  "poly.rave_chord_stab": "synth.brass",
  "poly.soft_horns": "synth.brass",
  "poly.fanfare": "synth.brass",
  "poly.riser": "synth.saw",
  "poly.downlifter": "synth.saw",
  "poly.noise_sweep": "synth.saw",
  "poly.laser_zap": "synth.square",
  "poly.random_bleeps": "synth.square",
  "poly.wind": "synth.saw",
  "poly.impact_boom": "synth.saw",
  "poly.siren": "synth.saw",
  // The larger catalogue: the nearest of the voices above.
  "drums.808_boom": "drums.808",
  "drums.909_punch": "drums.kit",
  "drums.trap_dark": "drums.808",
  "drums.lofi_tape": "drums.kit",
  "drums.industrial": "drums.kit",
  "drums.synthwave": "drums.808",
  "drums.jazz": "drums.kit",
  "drums.rock": "drums.kit",
  "drums.funk": "drums.kit",
  "drums.brushes": "drums.kit",
  "drums.samba": "drums.kit",
  "drums.baiao": "drums.kit",
  "drums.maracatu": "drums.kit",
  "drums.bossa": "drums.kit",
  "piano.bright": "keys.epiano",
  "piano.soft": "keys.epiano",
  "piano.honky_tonk": "keys.epiano",
  "piano.lofi": "keys.epiano",
  "piano.toy": "keys.bell",
  "keys.rhodes": "keys.epiano",
  "keys.suitcase": "keys.epiano",
  "keys.dx": "keys.epiano",
  "keys.stage": "keys.epiano",
  "keys.wurly_tremolo": "keys.epiano",
  "keys.clav_phaser": "keys.epiano",
  "organ.gospel": "keys.organ",
  "organ.full": "keys.organ",
  "organ.ballad": "keys.organ",
  "organ.rock": "keys.organ",
  "organ.principal": "organ.pipe",
  "keys.virginal": "keys.harpsichord",
  "keys.accordion": "keys.organ",
  "keys.musette": "keys.organ",
  "keys.harmonium": "keys.organ",
  "mallets.soft_marimba": "keys.bell",
  "mallets.hard_xylophone": "keys.bell",
  "mallets.motor_vibes": "keys.bell",
  "mallets.dry_vibes": "keys.bell",
  "mallets.music_box": "keys.bell",
  "mallets.mbira": "keys.bell",
  "mallets.balafon": "keys.bell",
  "mallets.gamelan": "keys.bell",
  "mallets.crystal": "keys.bell",
  "bells.church": "keys.bell",
  "bells.hand": "keys.bell",
  "bells.glass": "keys.bell",
  "bells.gong": "keys.bell",
  "bells.crotales": "keys.bell",
  "bells.chimes": "keys.bell",
  "guitar.muted": "guitar.steel",
  "guitar.jazz": "guitar.steel",
  "guitar.twelve": "guitar.steel",
  "guitar.flamenco": "guitar.nylon",
  "guitar.country": "guitar.steel",
  "guitar.clean": "guitar.steel",
  "guitar.crunch": "guitar.steel",
  "guitar.lead": "guitar.steel",
  "guitar.cavaquinho": "guitar.steel",
  "guitar.viola_caipira": "guitar.steel",
  "guitar.ukulele": "guitar.nylon",
  "guitar.banjo": "guitar.steel",
  "guitar.mandolin": "guitar.steel",
  "world.oud": "guitar.nylon",
  "world.koto": "guitar.steel",
  "world.shamisen": "guitar.steel",
  "world.sitar": "guitar.steel",
  "strings.violin_tasto": "synth.strings",
  "strings.violin_ponticello": "synth.strings",
  "strings.violin_legato": "synth.strings",
  "strings.violin_spiccato": "synth.pluck",
  "strings.rabeca": "synth.strings",
  "strings.viola_warm": "synth.strings",
  "strings.cello_warm": "synth.strings",
  "strings.cello_spiccato": "synth.pluck",
  "strings.bass_slow": "bass.finger",
  "strings.section_swell": "synth.strings",
  "strings.section_tremolo": "synth.strings",
  "strings.section_staccato": "synth.pluck",
  "strings.section_wide": "synth.strings",
  "bass.pick": "bass.finger",
  "bass.fretless": "bass.finger",
  "bass.muted": "bass.finger",
  "bass.slap_bright": "bass.finger",
  "bass.dub": "bass.808",
  "bass.808_boom": "bass.808",
  "bass.808_dirty": "bass.808",
  "bass.sub": "bass.808",
  "bass.squelch": "bass.acid",
  "bass.acid_square": "bass.acid",
  "bass.acid_wet": "bass.acid",
  "bass.pulse": "bass.synth",
  "bass.growl": "bass.synth",
  "bass.house": "bass.synth",
  "bass.fm": "bass.synth",
  "bass.fm_hard": "bass.synth",
  "flute.breathy": "synth.sine",
  "flute.pan": "synth.sine",
  "flute.pife": "synth.sine",
  "flute.shakuhachi": "synth.sine",
  "flute.bansuri": "synth.sine",
  "flute.piccolo": "synth.sine",
  "flute.ocarina": "synth.sine",
  "clarinet.chalumeau": "synth.square",
  "clarinet.klezmer": "synth.square",
  "sax.smooth": "synth.brass",
  "sax.growl": "synth.brass",
  "sax.breathy": "synth.brass",
  "trumpet.muted": "synth.brass",
  "trumpet.flugel": "synth.brass",
  "trumpet.mariachi": "synth.brass",
  "trombone.soft": "synth.brass",
  "trombone.growl": "synth.brass",
  "choir.eh": "synth.pad",
  "choir.ee": "synth.pad",
  "choir.oh": "synth.pad",
  "choir.uu": "synth.pad",
  "choir.soft": "synth.pad",
  "choir.whisper": "synth.pad",
  "choir.swell": "synth.pad",
  "voice.hum": "synth.sine",
  "voice.opera": "synth.sine",
  "voice.chop": "synth.sine",
  "voice.robot": "synth.square",
  "lead.fat_saw": "synth.lead",
  "lead.soft": "synth.triangle",
  "lead.theremin": "synth.sine",
  "lead.80s": "synth.lead",
  "lead.glide": "synth.lead",
  "lead.bit": "synth.square",
  "lead.scream": "synth.lead",
  "lead.pwm": "synth.lead",
  "lead.pluck_lead": "synth.pluck",
  "lead.flute_synth": "synth.sine",
  "pad.warm_slow": "synth.pad",
  "pad.glass_slow": "synth.pad",
  "pad.dark_sine": "synth.pad",
  "pad.analog_wide": "synth.pad",
  "pad.ensemble": "synth.strings",
  "pad.vocal": "synth.pad",
  "pad.tape": "synth.pad",
  "pad.space": "synth.pad",
  "pad.choir_dream": "synth.pad",
  "pad.sweep_slow": "synth.pad",
  "pad.pulse_soft": "synth.pad",
  "pluck.soft": "synth.pluck",
  "pluck.edm": "synth.pluck",
  "pluck.harp": "synth.pluck",
  "pluck.dream": "synth.pluck",
  "pluck.crystal": "synth.pluck",
  "pluck.chip": "synth.pluck",
  "brass.fat": "synth.brass",
  "brass.wide": "synth.brass",
  "brass.house_stab": "synth.brass",
  "brass.mellow": "synth.brass",
  "fx.storm": "synth.saw",
  "fx.riser_short": "synth.saw",
  "fx.zap_echo": "synth.square",
  "fx.sub_drop": "synth.saw",
  "fx.static": "synth.saw",
};

/** One sounding source and the gain that shapes it. */
interface SourceVoice {
  src: AudioScheduledSourceNode;
  gain: GainNode;
}

/** What `play` made, for `cancel`: Web Audio sources, or notes sent to a
 * Manguebyte part (which cancels them itself). */
export type Voice = SourceVoice | { mb: ManguebyteEngine; part: number };

/** A part that Manguebyte plays, by its number in the engine. */
interface MbPart {
  voice: string;
  kind: Instrument;
  index: number;
  /** Everything it plays has been downloaded and set up. */
  ready: boolean;
  failed: boolean;
  /** The engine has the part, so it must be removed when let go. */
  made: boolean;
}

/** A sound that could not be downloaded, and what plays instead. */
export interface SoundProblem {
  /** The voice; "" for Manguebyte's engine itself. */
  voice: string;
  /** "engine": Manguebyte did not start, the stand-in plays every voice;
   * "copy": the stand-in plays the voice from its own copy of the samples;
   * "synth": a synthesized voice like it plays, `instead`. */
  fallback: "engine" | "copy" | "synth";
  instead?: string;
  /** What went wrong (see `detailOf`). */
  detail: string;
}

interface Chain {
  input: GainNode;
  highpass: BiquadFilterNode;
  lowpass: BiquadFilterNode;
  volume: GainNode;
  pan: StereoPannerNode;
  delaySend: GainNode;
  delay: DelayNode;
  feedback: GainNode;
  reverbSend: GainNode;
  instrument: string;
  /** The voice's code: `bass.slap`, `piano.grand`. */
  voice: string;
  attack: number;
  release: number;
  /** The effects its chain names (`-> lowpass -> delay`). */
  effects: string[];
  /** The value each parameter is set up with, for `from bar 9 to 16` to
   * come back to. */
  configured: Map<string, number>;
  /** The Manguebyte part that sounds now, ready. */
  mb?: MbPart;
  /** The Manguebyte part being made for a new voice: until it is ready,
   * the voice before it goes on sounding. */
  next?: MbPart;
  /** It plays percussion its voice may have no keys for. */
  percussion: boolean;
  /** The drum machine beside the part's own sound, for that percussion. */
  perc?: MbPart;
  /** Settles when that drum machine is ready, or could not be made. */
  percLoading?: Promise<void>;
  /** The voice asked for last, ready or on its way. */
  wanted: string;
  /** The voice the part sounds with now; "" while the first one is still
   * downloading, and the part is silent. */
  heard: string;
  /** Settles when the voice asked for has arrived, or has failed and its
   * fallback has taken over. */
  loading?: Promise<void>;
  /** The effects last set up in Manguebyte, to know when they change. */
  effectsSet: string;
}

export class Engine {
  readonly ctx: AudioContext;
  private readonly master: GainNode;
  /** The last node before the speakers: what a recording takes. */
  private readonly output: AudioNode;
  /** What the speakers get, for drawing the sound (see scope.ts). */
  readonly analyser: AnalyserNode;
  private recorder: { rec: MediaRecorder; dest: MediaStreamAudioDestinationNode; chunks: Blob[] } | null = null;
  private readonly reverb: ConvolverNode;
  private readonly noise: AudioBuffer;
  private readonly chains = new Map<string, Chain>();
  private readonly plucks = new Map<number, AudioBuffer>();
  private readonly voices = new Set<SourceVoice>();
  /** The open hi-hat ringing in each part, for a closed one to choke. */
  private readonly openHats = new Map<Chain, SourceVoice>();
  /** Manguebyte's module, compiled once; null when it cannot run here, and
   * the stand-in plays everything. */
  private mbModule: Promise<WebAssembly.Module | null> | null = null;
  /** Manguebyte's engine, made when a part first needs it. */
  private mbEngine: Promise<ManguebyteEngine | null> | null = null;
  private mbLive: ManguebyteEngine | null = null;
  /** The piece's tuning, which every Manguebyte part that plays notes gets. */
  private tuning: Tuning | null = null;
  /** Where Manguebyte's output joins the stand-in's on the way out. */
  private readonly mbOut: GainNode;
  /** The DAW the parts play in, through the Aratu Bridge plugin on this
   * port; null when they play in the browser. */
  private daw: { port: number; bridge?: AratuBridge } | null = null;
  /** Tells the editor when the DAW connects, goes or sends its transport. */
  dawHooks: {
    state?(state: AratuBridge["state"]): void;
    transport?(t: NonNullable<AratuBridge["transport"]>): void;
  } = {};
  /** Each part's wave, as Manguebyte's part scope last gave it. */
  private readonly waves = new Map<string, { samples: Float32Array | null; asked: boolean }>();
  /** The module has no part scopes: the waves are drawn from the notes. */
  private scopesGone = false;
  private nextMbPart = 0;
  private readonly freeMbParts: number[] = [];
  /** The beats played before each bar, for synced effects. */
  private readonly beatAt = new Map<number, number>();
  /** Where each sampled voice played by Manguebyte stands, for the panel. */
  private readonly mbStates = new Map<string, "loading" | "ready" | "failed">();
  private notify: (code: string, state: "loading" | "ready" | "failed") => void = () => {};
  /** Why Manguebyte's engine could not start, when it could not (and was
   * not switched off). */
  private mbFailure: string | null = null;
  private mbFailureTold = false;
  /** The sounds that could not be downloaded, for the editor to say. */
  readonly problems: SoundProblem[] = [];
  private tellProblem: (p: SoundProblem) => void = () => {};
  private tellLoading: (voices: string[]) => void = () => {};
  private readonly sampler: Sampler;
  private readonly sampled: Set<string>;
  private readonly aliases: Record<string, string>;
  /** The voices made by the event being played, for `play` to return. */
  private made: Voice[] = [];
  private readonly base: string;

  constructor(catalogue?: VoiceCatalogue, base = document.baseURI) {
    this.ctx = new AudioContext({ latencyHint: "interactive" });
    const ctx = this.ctx;
    this.base = base;
    this.sampler = new Sampler(ctx);
    this.aliases = catalogue?.aliases ?? {};
    this.sampled = new Set(
      (catalogue?.families ?? []).flatMap((f) => f.groups.flatMap((g) => g.voices.filter((v) => v.sampled).map((v) => v.code))),
    );
    // The master: a gentle compressor glues the parts, then a little gain.
    // It is slow and light enough to let an accent through.
    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -12;
    comp.knee.value = 6;
    comp.ratio.value = 2.5;
    comp.attack.value = 0.02;
    comp.release.value = 0.15;
    const out = ctx.createGain();
    out.gain.value = 1.1;
    // Last, a limiter: fast and hard, it only acts on the rare peaks (an
    // accented strum with a golpe on top) that would otherwise clip. Its
    // threshold sits just under full scale, so the automatic make-up gain
    // stays tiny and the accents keep their distance from the other beats.
    const limit = ctx.createDynamicsCompressor();
    limit.threshold.value = -1.5;
    limit.knee.value = 0;
    limit.ratio.value = 20;
    limit.attack.value = 0.001;
    limit.release.value = 0.08;
    comp.connect(out).connect(limit).connect(ctx.destination);
    this.output = limit;
    this.analyser = ctx.createAnalyser();
    this.analyser.fftSize = 2048;
    this.analyser.smoothingTimeConstant = 0.7;
    limit.connect(this.analyser);
    this.master = ctx.createGain();
    this.master.gain.value = 0.7;
    this.master.connect(comp);
    this.mbOut = ctx.createGain();
    this.mbOut.connect(this.master);

    this.reverb = ctx.createConvolver();
    this.reverb.buffer = this.impulse(2.2);
    this.reverb.connect(this.master);

    const len = ctx.sampleRate;
    this.noise = ctx.createBuffer(1, len, ctx.sampleRate);
    const d = this.noise.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
  }

  /** A room: stereo noise decaying exponentially, darker as it fades. */
  private impulse(seconds: number): AudioBuffer {
    const rate = this.ctx.sampleRate;
    const len = Math.floor(rate * seconds);
    const buf = this.ctx.createBuffer(2, len, rate);
    for (let c = 0; c < 2; c++) {
      const d = buf.getChannelData(c);
      let lp = 0;
      for (let i = 0; i < len; i++) {
        const t = i / len;
        // A one-pole low-pass that closes over the tail.
        const k = 0.6 - 0.5 * t;
        lp += k * (Math.random() * 2 - 1 - lp);
        d[i] = lp * Math.exp(-5 * t) * (i < rate * 0.01 ? i / (rate * 0.01) : 1);
      }
    }
    return buf;
  }
  private chain(part: string): Chain {
    let c = this.chains.get(part);
    if (c) return c;
    const ctx = this.ctx;
    const input = ctx.createGain();
    const highpass = ctx.createBiquadFilter();
    highpass.type = "highpass";
    highpass.frequency.value = 10;
    const lowpass = ctx.createBiquadFilter();
    lowpass.type = "lowpass";
    lowpass.frequency.value = 20000;
    const volume = ctx.createGain();
    volume.gain.value = 0.8;
    const pan = ctx.createStereoPanner();
    const delaySend = ctx.createGain();
    delaySend.gain.value = 0;
    const delay = ctx.createDelay(2.5);
    delay.delayTime.value = 0.25;
    const feedback = ctx.createGain();
    feedback.gain.value = 0.35;
    const reverbSend = ctx.createGain();
    reverbSend.gain.value = 0;
    input.connect(highpass).connect(lowpass).connect(volume).connect(pan);
    pan.connect(this.master);
    pan.connect(delaySend).connect(delay);
    delay.connect(feedback).connect(delay);
    delay.connect(this.master);
    pan.connect(reverbSend).connect(this.reverb);
    c = {
      input,
      highpass,
      lowpass,
      volume,
      pan,
      delaySend,
      delay,
      feedback,
      reverbSend,
      instrument: "synth",
      voice: "synth.triangle",
      attack: 0.005,
      release: 0.15,
      effects: [],
      configured: new Map(),
      percussion: false,
      wanted: "",
      heard: "",
      effectsSet: "",
    };
    this.chains.set(part, c);
    return c;
  }

  /** Sets up every part of a program: its sound, its chain, its numbers.
   * While `playing`, parameters that move are left where they are. */
  configure(program: Program, playing = false): void {
    const moving = new Set(playing ? program.moving.map((m) => `${m.part}	${m.id}`) : []);
    for (const part of program.parts) this.configurePart(part, program.params, moving);
    const tuning = program.tuning ?? null;
    if (JSON.stringify(tuning) !== JSON.stringify(this.tuning)) {
      this.tuning = tuning;
      for (const c of this.chains.values()) {
        for (const part of [c.mb, c.next]) if (part?.made) void this.tuneMb(part);
      }
    }
  }

  /** Gives a Manguebyte part the piece's tuning (`tuning:`). Drums have
   * none, and an engine of revision 0 cannot: they play as written, in
   * twelve equal steps, as the stand-in always does. */
  private async tuneMb(part: MbPart): Promise<void> {
    const engine = this.mbLive;
    if (!engine || engine.revision < 1 || KIT_KINDS.has(part.kind)) return;
    try {
      await engine.setTuning(part.index, this.tuning);
    } catch (error) {
      console.warn("Manguebyte:", error);
    }
  }

  private configurePart(part: PartInfo, globals: ParamValue[], moving: Set<string>): void {
    const c = this.chain(part.name);
    c.instrument = part.instrument;
    c.percussion = part.percussion;
    const written = part.chain[0] ?? "";
    const head = this.aliases[written] ?? written;
    const isBass = /bass|baixo|bajo/i.test(part.name);
    const known = head.includes(".") || this.mbVoice(head) !== null;
    c.voice = known
      ? head
      : part.instrument === "drums"
        ? "drums.kit"
        : part.instrument === "guitar"
          ? "guitar.nylon"
          : part.instrument === "keys"
            ? "keys.epiano"
            : isBass
              ? "bass.synth"
              : "synth.triangle";
    c.effects = part.chain.filter((n) => MB_EFFECTS.has(n) || n === "reverb");
    // The voice starts on its way now; it sounds once it has arrived.
    this.route(c);
    this.routePerc(c);
    if (c.effectsSet !== c.effects.join(">")) {
      if (c.mb?.ready) void this.mbChain(c, c.mb);
      if (c.perc?.ready) void this.mbChain(c, c.perc);
    }
    // Defaults from the chain, then the numbers written in the piece.
    const now = this.ctx.currentTime;
    const defaults: ParamValue[] = [
      { id: "volume", value: 0.8 },
      { id: "pan", value: 0 },
      { id: "lowpass.cutoff", value: part.chain.includes("lowpass") ? 1500 : isBass && !head ? 900 : 20000 },
      { id: "lowpass.resonance", value: 0.2 },
      { id: "highpass.cutoff", value: part.chain.includes("highpass") ? 300 : 10 },
      { id: "reverb.mix", value: part.chain.includes("reverb") ? 0.3 : 0.08 },
      { id: "delay.mix", value: part.chain.includes("delay") ? 0.25 : 0 },
      { id: "delay.time", value: 0.25 },
      { id: "delay.feedback", value: 0.35 },
      { id: "attack", value: 5 },
      { id: "release", value: 150 },
      { id: "master.gain", value: 0 },
    ];
    for (const p of [...defaults, ...globals, ...part.params]) {
      c.configured.set(p.id, p.value);
      if (moving.has(`${part.name}	${p.id}`) || moving.has(`all	${p.id}`)) continue;
      this.setParam(c, p.id, p.value, now);
    }
  }

  /** Sets a parameter at `when`; with `glide`, the sound moves to it
   * smoothly over the seconds before, as a moving parameter does. */
  private setParam(c: Chain, id: string, v: number, when: number, glide = 0): void {
    // Manguebyte plays the part: it gets the value; the stand-in's chain
    // follows too, for what it still plays of the part.
    // A `build` opens a highpass on parts whose chain does not name one:
    // Manguebyte switches the effect on for them first.
    if (c.mb?.ready && id.startsWith("highpass.") && !c.effects.includes("highpass")) {
      c.effects.push("highpass");
      void this.mbChain(c, c.mb);
      if (c.perc?.ready) void this.mbChain(c, c.perc);
    }
    if (c.mb?.ready) this.mbParam(c.mb, id, v, when);
    if (c.perc?.ready) this.mbParam(c.perc, id, v, when);
    const set = (p: AudioParam, value: number): void => {
      if (glide > 0) p.setTargetAtTime(value, Math.max(when - glide, 0), glide / 3);
      else p.setTargetAtTime(value, when, 0.015);
    };
    switch (id) {
      case "volume":
        return set(c.volume.gain, v);
      case "pan":
        return set(c.pan.pan, v);
      case "lowpass.cutoff":
        return set(c.lowpass.frequency, v);
      case "lowpass.resonance":
        return set(c.lowpass.Q, 0.5 + v * 18);
      case "highpass.cutoff":
        return set(c.highpass.frequency, v);
      case "highpass.resonance":
        return set(c.highpass.Q, 0.5 + v * 18);
      case "reverb.mix":
        return set(c.reverbSend.gain, v);
      case "delay.mix":
        return set(c.delaySend.gain, v);
      case "delay.time":
        return set(c.delay.delayTime, Math.min(v, 2.5));
      case "delay.feedback":
        return set(c.feedback.gain, Math.min(v, 0.95));
      case "attack":
        c.attack = v / 1000;
        return;
      case "release":
        c.release = v / 1000;
        return;
    }
  }

  /** Changes one parameter now, as a knob does. */
  setNow(part: string, id: string, value: number): void {
    const targets = part === "all" ? [...this.chains.values()] : [this.chains.get(part)];
    for (const c of targets) if (c) this.setParam(c, id, value, this.ctx.currentTime);
  }

  /** What Manguebyte plays a voice with, if it has it. */
  private mbVoice(voice: string): MbVoice | null {
    return MB_VOICES[voice] ?? (this.sampled.has(voice) ? { kind: "sampler" } : null);
  }

  /** Starts a part's voice on its way when it changes: in a Manguebyte
   * part of its own when Manguebyte plays it, else in the stand-in. A
   * voice sounds only once it has been downloaded; until then the voice
   * before it goes on sounding, or, for a new part, nothing. */
  private route(c: Chain): void {
    if (c.wanted === c.voice) return;
    c.wanted = c.voice;
    // A part still being made for a voice no longer wanted: `startMb` sees
    // it is not `next` any more and lets it go.
    c.next = undefined;
    const want = this.mbVoice(c.voice);
    const loading = (want ? this.startMb(c, c.voice, want) : this.startStandIn(c, c.voice)).finally(() => {
      if (c.loading === loading) c.loading = undefined;
      this.loadingChanged();
    });
    c.loading = loading;
    this.loadingChanged();
  }

  /** Gives a part that plays percussion its own voice has no keys for a
   * drum machine beside it, in Manguebyte, with the part's effects and
   * numbers; lets it go when the part no longer needs it. */
  private routePerc(c: Chain): void {
    const own = this.mbVoice(c.voice)?.kind;
    const needed = c.percussion && own !== "drum_kit" && Engine.manguebyteWanted();
    if (!needed) {
      if (c.perc) this.dropPart(c.perc);
      c.perc = undefined;
      return;
    }
    if (c.perc || c.percLoading) return;
    const loading = this.startPerc(c).finally(() => {
      if (c.percLoading === loading) c.percLoading = undefined;
    });
    c.percLoading = loading;
  }

  private async startPerc(c: Chain): Promise<void> {
    const engine = await this.engineMb();
    if (!engine) return;
    const part: MbPart = {
      voice: "percussion",
      kind: "drum_kit",
      index: this.takeMbPart(),
      ready: false,
      failed: false,
      made: false,
    };
    try {
      await engine.createPart(part.index, "drum_kit", "none");
      part.made = true;
      // The percussion is the same on every kit; the acoustic one is set.
      engine.setPreset(part.index, "drum_kit", "acoustic", this.ctx.currentTime);
      await this.mbChain(c, part);
      if (!c.percussion) return this.dropPart(part);
      part.ready = true;
      c.perc = part;
    } catch (error) {
      // The stand-in goes on playing the percussion.
      console.warn("Manguebyte:", error);
      this.dropPart(part);
    }
  }

  /** Settles when every part named (every part, when none are) sounds with
   * the voice asked for: downloaded, or failed with its fallback playing.
   * There is no time limit here; each download has its own. */
  async ready(parts?: string[]): Promise<void> {
    const chains = () =>
      parts ? parts.flatMap((n) => this.chains.get(n) ?? []) : [...this.chains.values()];
    for (;;) {
      const waits = chains().flatMap((c) => [c.loading, c.percLoading].filter((w) => w !== undefined));
      if (waits.length === 0) return;
      await Promise.allSettled(waits);
    }
  }

  /** The voices on their way now, each once. */
  loadingVoices(): string[] {
    return [...new Set([...this.chains.values()].filter((c) => c.loading).map((c) => c.wanted))];
  }

  private loadingChanged(): void {
    this.tellLoading(this.loadingVoices());
  }

  /** Tells the editor which voices are downloading, whenever that changes. */
  set onLoading(f: (voices: string[]) => void) {
    this.tellLoading = f;
  }

  /** Tells the editor about a sound that could not be downloaded. */
  set onProblem(f: (p: SoundProblem) => void) {
    this.tellProblem = f;
  }

  private problem(p: SoundProblem): void {
    console.warn("Aratu: a sound could not be downloaded", p);
    this.problems.push(p);
    this.tellProblem(p);
  }

  private takeMbPart(): number {
    return this.freeMbParts.pop() ?? this.nextMbPart++;
  }

  /** Lets a Manguebyte part go: its notes, then the part itself, and gives
   * its number back. Only `startMb` drops a part it is still making. */
  private dropPart(part: MbPart): void {
    const engine = this.mbLive;
    if (!engine || !part.made) {
      this.freeMbParts.push(part.index);
      return;
    }
    part.made = false;
    engine.allNotesOff(part.index);
    window.setTimeout(() => {
      void engine.removePart(part.index).then(() => this.freeMbParts.push(part.index));
    }, 600);
  }

  /** The part sounds with `voice` from now on, in the stand-in. */
  private hear(c: Chain, voice: string): void {
    if (c.mb) {
      this.dropPart(c.mb);
      c.mb = undefined;
    }
    c.heard = voice;
  }

  /** The stand-in takes a voice: its own voices are made on the spot, a
   * recorded one sounds once its samples have arrived, and if they cannot
   * be downloaded, a synthesized voice like it plays, and the editor says
   * so. `after` is what Manguebyte could not do first, if anything. */
  private async startStandIn(c: Chain, voice: string, after?: string): Promise<void> {
    if (!this.sampled.has(voice)) {
      if (c.wanted === voice) this.hear(c, voice);
      return;
    }
    const loaded = await this.sampler.load(voice);
    if (c.wanted !== voice) return;
    if (loaded && after) this.problem({ voice, fallback: "copy", detail: after });
    if (!loaded) {
      const instead = STAND_IN[voice] ?? "synth.triangle";
      this.problem({ voice, fallback: "synth", instead, detail: after ?? this.sampler.error(voice) ?? "network" });
    }
    this.hear(c, voice);
  }

  /** Why the DAW could not be reached, last time. */
  private dawError = "";
  /** The DAW's beat the piece's first bar fell on, while the DAW plays. */
  private dawStart: number | null = null;

  /** Ties the piece's first bar, at `at` on the audio clock, to the beat the
   * DAW is on then, if it plays. */
  anchorDaw(at: number): void {
    const bridge = this.bridge;
    this.dawStart = bridge?.transport?.playing ? bridge.beatAt(at) : null;
  }

  /** Where on the audio clock the DAW reaches the piece's `elapsed` seconds,
   * at its tempo: null when it does not play, or loops, and the page's own
   * clock goes on. */
  lockedTime(elapsed: number): number | null {
    const bridge = this.bridge;
    const t = bridge?.transport;
    if (!bridge || !t?.playing || this.dawStart === null || t.loopEnd > t.loopStart) return null;
    return bridge.timeAtBeat(this.dawStart + (elapsed * t.tempo) / 60);
  }

  /** The bridge to the DAW, while the parts play there. */
  get bridge(): AratuBridge | null {
    return this.daw?.bridge ?? null;
  }

  /** Plays in the DAW whose Aratu Bridge plugin listens on `port`, or, with
   * null, in the browser again. Every part is made again in the engine it
   * moves to; what sounds stops. Rejects, and stays in the browser, when the
   * plugin cannot be reached. */
  async useDaw(port: number | null): Promise<void> {
    this.allOff();
    const old = this.mbEngine;
    this.mbEngine = null;
    this.mbLive = null;
    this.daw = port === null ? null : { port };
    for (const c of this.chains.values()) {
      c.mb = undefined;
      c.next = undefined;
      c.perc = undefined;
      c.percLoading = undefined;
      c.wanted = "";
      c.effectsSet = "";
    }
    this.nextMbPart = 0;
    this.freeMbParts.length = 0;
    this.waves.clear();
    this.scopesGone = false;
    // In the DAW the sound is the plugin's: the browser stays quiet.
    this.master.gain.setTargetAtTime(port === null ? 0.7 : 0, this.ctx.currentTime, 0.02);
    void old?.then((e) => e?.close()).catch(() => {});
    await this.ctx.resume();
    if (port === null) return;
    const engine = await this.engineMb();
    if (!engine) {
      const detail = this.dawError;
      this.daw = null;
      this.mbEngine = null;
      this.master.gain.setTargetAtTime(0.7, this.ctx.currentTime, 0.02);
      throw new Error(detail || "the plugin could not be reached");
    }
  }

  /** Makes every part again in the engine, as after the plugin's engine
   * was reset. */
  private remake(): void {
    for (const c of this.chains.values()) {
      c.mb = undefined;
      c.next = undefined;
      c.perc = undefined;
      c.percLoading = undefined;
      c.wanted = "";
      c.effectsSet = "";
      this.route(c);
      this.routePerc(c);
    }
  }

  /** The bridge to the DAW: the page's audio clock is its clock, so every
   * time given here becomes a beat on the DAW's timeline. */
  private async connectDaw(port: number): Promise<ManguebyteEngine> {
    const bridge = await limited(
      AratuBridge.connect({ port, clock: () => this.ctx.currentTime, name: "Aratu" }),
    );
    if (this.daw?.port !== port) {
      void bridge.close();
      throw new Error("the DAW was let go while connecting");
    }
    this.daw.bridge = bridge;
    // A plugin from before tunings says so: the piece then plays in twelve
    // equal steps there.
    await bridge.queryRevision();
    bridge.onstate = (state) => {
      if (state === "closed" || state === "error") {
        if (this.daw?.bridge === bridge) this.mbLive = null;
      }
      this.dawHooks.state?.(state);
    };
    bridge.ontransport = (t) => this.dawHooks.transport?.(t);
    bridge.onnotice = (n) => {
      if (n.code === 1) this.remake();
    };
    this.dawHooks.state?.(bridge.state);
    return bridge;
  }

  /** Manguebyte's engine, made once, its output joining the stand-in's. */
  private engineMb(): Promise<ManguebyteEngine | null> {
    const daw = this.daw;
    if (daw) {
      this.mbEngine ??= this.connectDaw(daw.port)
        .then((engine) => {
          this.mbLive = engine;
          return engine;
        })
        .catch((error: unknown) => {
          console.warn("Aratu Bridge:", error);
          this.dawError = error instanceof Error ? error.message : String(error);
          return null;
        });
      return this.mbEngine;
    }
    this.mbEngine ??= (async () => {
      const module = await this.moduleOf();
      if (!module) return null;
      const engine = await limited(
        ManguebyteEngine.create(this.ctx, {
          wasm: module,
          workletUrl: new URL("manguebyte/worklet.js", this.base),
        }),
      );
      engine.node.connect(this.mbOut);
      this.mbLive = engine;
      return engine;
    })().catch((error: unknown) => {
      console.warn("Manguebyte:", error);
      this.mbFailure = detailOf(error);
      return null;
    });
    return this.mbEngine;
  }

  private moduleOf(): Promise<WebAssembly.Module | null> {
    this.mbModule ??= (async () => {
      if (typeof AudioWorkletNode === "undefined" || !this.ctx.audioWorklet) {
        this.mbFailure = "text:AudioWorklet";
        return null;
      }
      // The Sounds panel can turn Manguebyte off: everything then plays in
      // the stand-in, a way out on stage if something goes wrong.
      if (!Engine.manguebyteWanted()) return null;
      try {
        const version = new URL(import.meta.url).searchParams.get("v");
        const url = new URL(`manguebyte/manguebyte_web.wasm${version ? `?v=${version}` : ""}`, this.base);
        const r = await limited(fetch(url));
        if (!r.ok) throw new Error(`${url.pathname}: ${r.status}`);
        return await WebAssembly.compile(await limited(r.arrayBuffer()));
      } catch (error) {
        this.mbFailure = detailOf(error);
        return null;
      }
    })();
    return this.mbModule;
  }

  /** Whether the person wants Manguebyte to play (the Sounds panel's
   * switch, kept in this browser). */
  static manguebyteWanted(): boolean {
    try {
      return localStorage.getItem("aratu.manguebyte") !== "off";
    } catch {
      return true;
    }
  }

  /** Makes a Manguebyte part for `voice`, downloads what it plays, and
   * only then lets it sound in place of the voice before it. If
   * Manguebyte cannot start, or the voice cannot be downloaded, the
   * stand-in takes the voice and the editor says what happened. */
  private async startMb(c: Chain, voice: string, want: MbVoice): Promise<void> {
    const part: MbPart = { voice, kind: want.kind, index: this.takeMbPart(), ready: false, failed: false, made: false };
    c.next = part;
    const sampled = part.kind === "sampler" || part.kind === "sampler_kit";
    if (sampled) this.setMbState(voice, "loading");
    const engine = await this.engineMb();
    if (!engine) {
      if (c.next === part) c.next = undefined;
      this.dropPart(part);
      if (sampled) this.setMbState(voice, "failed");
      // Switched off in the Sounds panel, the stand-in simply plays; when
      // Manguebyte could not start, the editor says so, once.
      if (this.mbFailure && !this.mbFailureTold) {
        this.mbFailureTold = true;
        this.problem({ voice: "", fallback: "engine", detail: this.mbFailure });
      }
      if (c.wanted === voice) await this.startStandIn(c, voice);
      return;
    }
    try {
      await engine.createPart(part.index, part.kind, "none");
      part.made = true;
      if (c.next !== part) return this.dropPart(part);
      const now = this.ctx.currentTime;
      if (want.preset) engine.setPreset(part.index, part.kind as PresetKind, want.preset, now);
      for (const [id, v] of Object.entries(want.knobs ?? {})) engine.setParam(part.index, id, v, now);
      if (this.tuning) await this.tuneMb(part);
      if (sampled) {
        await limited(engine.loadSfz(part.index, `samples/${voice}/voice.sfz`, { base: this.base }));
        if (c.next !== part) return this.dropPart(part);
      }
      // Its effects and numbers as they are now, then it takes over.
      await this.mbChain(c, part);
      if (c.next !== part) return this.dropPart(part);
      part.ready = true;
      c.next = undefined;
      const old = c.mb;
      c.mb = part;
      c.heard = voice;
      if (old) this.dropPart(old);
      if (sampled) this.setMbState(voice, "ready");
    } catch (error) {
      console.warn("Manguebyte:", error);
      if (c.next === part) c.next = undefined;
      this.dropPart(part);
      if (sampled) this.setMbState(voice, "failed");
      if (c.wanted !== voice) return;
      // The stand-in takes the voice; it says what Manguebyte could not do.
      const detail = detailOf(error);
      if (this.sampled.has(voice)) return this.startStandIn(c, voice, detail);
      this.problem({ voice, fallback: "synth", instead: voice, detail });
      this.hear(c, voice);
    }
  }

  /** The part's effects and numbers, now in Manguebyte: the effects its
   * chain names switched on, every other one off, and each value set up. */
  private async mbChain(c: Chain, part: MbPart): Promise<void> {
    const engine = this.mbLive;
    if (!engine) return;
    const now = this.ctx.currentTime;
    const effects: Record<string, Record<string, number>> = {};
    const own = MB_VOICES[part.voice]?.fx ?? {};
    for (const [e, numbers] of Object.entries(own)) effects[e] = { ...numbers };
    for (const e of c.effects) {
      if (e === "tube") effects.drive ??= { ...TUBE };
      else if (e === "drive") effects.drive = { ...own.drive };
      else if (MB_EFFECTS.has(e)) effects[e] = { ...own[e] };
    }
    c.effectsSet = c.effects.join(">");
    await engine.setEffects(part.index, effects, now);
    for (const [id, v] of c.configured) this.mbParam(part, id, v, now);
  }

  /** Sends a parameter to a Manguebyte part, in Manguebyte's terms: the
   * volume as the part's gain in decibels, the reverb as the send to the
   * shared reverb, the stand-in's envelope as the synth's. */
  private mbParam(part: MbPart, id: string, v: number, when: number): void {
    const engine = this.mbLive;
    if (!engine) return;
    const i = part.index;
    switch (id) {
      case "volume": {
        // Manguebyte brings every instrument to the same loudness.
        const level = v;
        engine.setParam(i, "gain", level > 0 ? Math.max(-60, 20 * Math.log10(level)) : -60, when);
        return;
      }
      case "reverb.mix":
        engine.setSend(i, v, when);
        return;
      case "attack":
      case "release":
        if (part.kind === "synth" && !(id in (MB_VOICES[part.voice]?.knobs ?? {}))) {
          engine.setParam(i, `synth.${id}`, v / 1000, when);
        }
        return;
      case "highpass.cutoff":
        engine.setParam(i, id, Math.max(20, v), when);
        return;
      case "tube.drive":
      case "tube.output":
      case "tube.mix":
        engine.setParam(i, TUBE_PARAMS[id], v, when);
        return;
      case "master.gain":
        // Manguebyte plays every instrument at -24 LUFS, about 5 dB under
        // where the stand-in's voices sit: the lift goes before its
        // true-peak limiter, which keeps holding the peaks.
        engine.setParam(i, id, Math.min(12, v + MB_LIFT), when);
        return;
      default:
        engine.setParam(i, id, v, when);
    }
  }

  /** Synced effects (`tremolo.sync`, `delay.sync`) follow the piece: the
   * tempo and the beat at each bar line. */
  bar(info: BarInfo, at: number): void {
    const engine = this.mbLive;
    if (!engine) return;
    const before = this.beatAt.get(info.bar) ?? 0;
    this.beatAt.set(info.bar + 1, before + info.beats);
    const first = [...this.chains.values()].find((c) => c.mb?.ready)?.mb;
    // In a DAW the plugin gives the engine the DAW's tempo itself.
    if (!first || this.daw) return;
    engine.setParam(first.index, "master.tempo", info.bpm, at);
    engine.setParam(first.index, "master.beat", before, at);
  }

  private setMbState(code: string, state: "loading" | "ready" | "failed"): void {
    this.mbStates.set(code, state);
    this.notify(code, state);
  }

  /** Sends an event to the part's Manguebyte engine, when it plays the part. */
  private playMb(c: Chain, e: AratuEvent, when: number): boolean {
    const part = c.mb;
    const engine = this.mbLive;
    if (!part || !engine || !part.ready) return false;
    const velocity = Math.max(0.01, Math.min(1, e.vel / 127));
    const accent = e.acc === 1;
    const i = part.index;
    if (e.drum) {
      // The part's own kit plays the drums it has keys for: a drum machine
      // every one, the 808-style kit its clap too. The rest go to the drum
      // machine beside the part.
      let own: number | undefined;
      if (part.kind === "drum_kit") own = MB_DRUMS[e.drum] ?? PERC_KEYS[e.drum];
      else if (part.kind === "analog_kit" && e.drum === "clap") own = 39;
      else if (KIT_KINDS.has(part.kind)) own = MB_DRUMS[e.drum];
      if (own !== undefined) {
        engine.noteOn(i, own, velocity, when, 0, accent);
      } else {
        const perc = c.perc;
        const key = PERC_KEYS[e.drum];
        if (!perc?.ready || key === undefined) return false;
        engine.noteOn(perc.index, key, velocity, when, 0, accent);
        this.made.push({ mb: engine, part: perc.index });
        return true;
      }
    } else if (e.note !== undefined) {
      if (KIT_KINDS.has(part.kind)) return false;
      engine.noteOn(i, e.note, velocity, when, 0, accent);
      engine.noteOff(i, e.note, when + Math.max(e.dur, 0.02));
    } else {
      return false;
    }
    this.made.push({ mb: engine, part: i });
    return true;
  }

  /** Schedules an event; returns the voices it made, for `cancel`. */
  play(e: AratuEvent, when: number): Voice[] {
    this.made = [];
    if (e.param !== undefined && e.value !== undefined) {
      const targets = e.part === "all" ? [...this.chains.values()] : [this.chain(e.part)];
      for (const c of targets) {
        // A range is over: back to how the part is set up.
        const value = e.reset ? c?.configured.get(e.param) : e.value;
        if (c && value !== undefined) this.setParam(c, e.param, value, when, e.glide ?? 0);
      }
      return this.made;
    }
    const c = this.chain(e.part);
    // Its first voice is still downloading: the part waits in silence.
    if (!c.heard) return this.made;
    if (this.playMb(c, e, when)) return this.made;
    // Loudness grows faster than velocity, so the step from mf to an
    // accent is heard; mf itself stays where it was.
    const g = Math.pow(e.vel / 127, 2) * 0.72;
    if (e.drum) this.drum(c, e.drum, when, g);
    else if (e.note !== undefined) this.note(c, e.note, when, Math.max(e.dur, 0.02), g, e.acc === 1);
    return this.made;
  }

  /** Where a sampled voice stands: not asked for, coming, ready, failed. */
  sampleState(code: string): "idle" | "loading" | "ready" | "failed" {
    const mb = this.mbStates.get(code);
    if (mb === "ready" || mb === "loading") return mb;
    const own = this.sampler.state(code);
    return own === "idle" && mb === "failed" ? "failed" : own;
  }

  /** Tells the Sounds panel when a sampled voice arrives. */
  set onSample(f: (code: string, state: "loading" | "ready" | "failed") => void) {
    this.notify = f;
    this.sampler.onChange = f;
  }

  /** Which engine plays a voice now, for the panel: Manguebyte or the
   * stand-in. */
  playedBy(code: string): "manguebyte" | "stand-in" {
    for (const c of this.chains.values()) if (c.mb?.voice === code && c.mb.ready) return "manguebyte";
    return "stand-in";
  }

  /** The latest sound a part put into the mix, its two channels averaged:
   * what the last read of Manguebyte's part scope brought, with the next
   * read asked for (a message each way when the page has no shared
   * memory). Null when Manguebyte does not play the part, or its module
   * has no scopes. */
  partWave(part: string, frames = 2048): Float32Array | null {
    const engine = this.mbLive;
    const mb = this.chains.get(part)?.mb;
    if (!engine || !mb?.ready || this.scopesGone) return null;
    let wave = this.waves.get(part);
    if (!wave) this.waves.set(part, (wave = { samples: null, asked: false }));
    const w = wave;
    if (!w.asked) {
      w.asked = true;
      engine.partScope(mb.index, frames).then(
        (s) => {
          w.asked = false;
          if (!s) {
            w.samples = null;
            return;
          }
          const mono = new Float32Array(s.left.length);
          for (let i = 0; i < mono.length; i++) mono[i] = (s.left[i] + s.right[i]) / 2;
          w.samples = mono;
        },
        () => {
          this.scopesGone = true;
        },
      );
    }
    return w.samples;
  }

  /** The voice the stand-in plays a part with: the one it sounds with
   * now, from its samples when they have arrived; a recorded voice whose
   * samples could not be downloaded plays a synthesized voice like it. */
  private sounding(c: Chain): { voice: string; loaded?: Loaded } {
    const voice = c.heard;
    if (!this.sampled.has(voice)) return { voice };
    const loaded = this.sampler.get(voice);
    if (loaded) return { voice, loaded };
    return { voice: STAND_IN[voice] ?? "synth.triangle" };
  }

  /** Silences voices scheduled but not yet sounding, as when a version of
   * the piece is replaced inside a bar. */
  cancel(voices: Voice[], from: number): void {
    const parts = new Map<number, ManguebyteEngine>();
    for (const v of voices) {
      if ("mb" in v) {
        parts.set(v.part, v.mb);
        continue;
      }
      if (!this.voices.delete(v)) continue;
      v.gain.disconnect();
      try {
        v.src.stop(from);
      } catch {
        // Already stopped: nothing more to do.
      }
    }
    // Manguebyte drops what is left of the part and fades what sounds.
    for (const [part, engine] of parts) engine.cancel(part, from);
  }

  /** Forgets the parameter changes scheduled from `from` on. */
  cancelParams(from: number): void {
    for (const c of this.chains.values()) {
      const params = [
        c.highpass.frequency,
        c.highpass.Q,
        c.lowpass.frequency,
        c.lowpass.Q,
        c.volume.gain,
        c.pan.pan,
        c.delaySend.gain,
        c.delay.delayTime,
        c.feedback.gain,
        c.reverbSend.gain,
      ];
      for (const p of params) p.cancelScheduledValues(from);
    }
  }

  private track(src: AudioScheduledSourceNode, gain: GainNode): void {
    const v = { src, gain };
    this.voices.add(v);
    this.made.push(v);
    src.onended = () => {
      this.voices.delete(v);
      gain.disconnect();
    };
  }

  private noiseSource(when: number, length: number): AudioBufferSourceNode {
    const src = this.ctx.createBufferSource();
    src.buffer = this.noise;
    src.loop = true;
    src.loopStart = Math.random() * 0.5;
    src.start(when, Math.random() * 0.5);
    src.stop(when + length);
    return src;
  }

  /** A short burst of filtered noise into `dest`. */
  private noiseHit(dest: AudioNode, when: number, type: BiquadFilterType, freq: number, q: number, peak: number, decay: number): SourceVoice {
    const gain = this.ctx.createGain();
    const n = this.noiseSource(when, decay * 4 + 0.05);
    const f = this.ctx.createBiquadFilter();
    f.type = type;
    f.frequency.value = freq;
    f.Q.value = q;
    n.connect(f).connect(gain).connect(dest);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(peak, when + 0.001);
    gain.gain.setTargetAtTime(0.0001, when + 0.001, decay);
    this.track(n, gain);
    return { src: n, gain };
  }

  /** A bell or a triangle: a few sine partials dying away together. */
  private ring(c: Chain, when: number, peak: number, partials: number[], decay: number): void {
    const gain = this.ctx.createGain();
    gain.connect(c.input);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(peak, when + 0.002);
    gain.gain.setTargetAtTime(0.0001, when + 0.002, decay);
    partials.forEach((f, i) => {
      const o = this.ctx.createOscillator();
      o.type = "sine";
      o.frequency.value = f;
      const og = this.ctx.createGain();
      og.gain.value = 1 / (i + 1);
      o.connect(og).connect(gain);
      o.start(when);
      o.stop(when + decay * 6 + 0.05);
      this.track(o, gain);
    });
  }

  /** The six square waves of an analogue cymbal, high-passed. */
  private metal(dest: AudioNode, when: number, peak: number, decay: number, cutoff: number): void {
    const gain = this.ctx.createGain();
    const hp = this.ctx.createBiquadFilter();
    hp.type = "highpass";
    hp.frequency.value = cutoff;
    hp.connect(gain).connect(dest);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(peak, when + 0.002);
    gain.gain.setTargetAtTime(0.0001, when + 0.002, decay);
    const stop = when + decay * 5 + 0.05;
    for (const f of [205.3, 304.4, 369.6, 522.7, 540, 800]) {
      const o = this.ctx.createOscillator();
      o.type = "square";
      o.frequency.value = f * 1.7;
      o.connect(hp);
      o.start(when);
      o.stop(stop);
      this.track(o, gain);
    }
  }

  /** A tom: a skin tuned to `freq` that falls a little as it rings. */
  private tom(c: Chain, when: number, g: number, bright: number, freq: number, decay: number): void {
    const gain = this.ctx.createGain();
    gain.connect(c.input);
    // The skin and its first overtone.
    for (const [ratio, level] of [[1, 1], [1.6, 0.25]]) {
      const o = this.ctx.createOscillator();
      o.type = "sine";
      o.frequency.setValueAtTime(freq * ratio * (1 + 0.35 * Math.min(bright, 1.2)), when);
      o.frequency.exponentialRampToValueAtTime(freq * ratio, when + 0.04);
      o.frequency.exponentialRampToValueAtTime(freq * ratio * 0.9, when + decay * 3);
      const og = this.ctx.createGain();
      og.gain.value = level;
      o.connect(og).connect(gain);
      o.start(when);
      o.stop(when + decay * 5 + 0.05);
      this.track(o, gain);
    }
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(g * 1.3, when + 0.002);
    gain.gain.setTargetAtTime(0.0001, when + 0.01, decay);
    // The stick on the skin.
    this.noiseHit(c.input, when, "bandpass", freq * 8, 1, g * 0.3, 0.012);
  }

  /** A recorded drum hit; a closed hat chokes an open one. */
  private hit(c: Chain, name: string, buffer: AudioBuffer, when: number, g: number): void {
    const ctx = this.ctx;
    if (name === "closed-hat") this.chokeOpenHat(c, when);
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    const gain = ctx.createGain();
    const level: Record<string, number> = { kick: 1.6, snare: 1.3, "closed-hat": 0.7, "open-hat": 0.7, ride: 0.6, crash: 0.8 };
    gain.gain.value = g * (level[name] ?? 1.2);
    // Softer hits are darker as well as quieter.
    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 3000 + 17000 * Math.min(g / 0.6, 1);
    src.connect(lp).connect(gain).connect(c.input);
    src.start(when);
    this.track(src, gain);
    if (name === "open-hat") this.openHats.set(c, { src, gain });
  }

  private chokeOpenHat(c: Chain, when: number): void {
    const open = this.openHats.get(c);
    if (open) {
      open.gain.gain.cancelScheduledValues(when);
      open.gain.gain.setTargetAtTime(0.0001, when, 0.006);
      this.openHats.delete(c);
    }
  }

  /** A kit after the Roland TR-808: sine kick and toms, metallic hats. */
  private drum808(c: Chain, name: string, when: number, g: number): void {
    const ctx = this.ctx;
    const boom = (from: number, to: number, decay: number, level: number) => {
      const gain = ctx.createGain();
      gain.connect(c.input);
      const o = ctx.createOscillator();
      o.frequency.setValueAtTime(from, when);
      o.frequency.exponentialRampToValueAtTime(to, when + 0.06);
      o.connect(gain);
      gain.gain.setValueAtTime(0.0001, when);
      gain.gain.linearRampToValueAtTime(g * level, when + 0.002);
      gain.gain.setTargetAtTime(0.0001, when + 0.01, decay);
      o.start(when);
      o.stop(when + decay * 6 + 0.05);
      this.track(o, gain);
    };
    switch (name) {
      case "kick":
        boom(130, 48, 0.35, 2.2);
        this.noiseHit(c.input, when, "highpass", 2500, 0.7, g * 0.25, 0.003);
        return;
      case "snare":
        boom(330, 180, 0.05, 0.6);
        this.noiseHit(c.input, when, "highpass", 1800, 0.7, g * 0.9, 0.09);
        return;
      case "closed-hat":
        this.chokeOpenHat(c, when);
        this.metal(c.input, when, g * 0.35, 0.025, 8000);
        return;
      case "open-hat": {
        const before = this.made.length;
        this.metal(c.input, when, g * 0.3, 0.22, 7500);
        const v = this.made[before];
        if (v && !("mb" in v)) this.openHats.set(c, v);
        return;
      }
      case "ride":
        this.metal(c.input, when, g * 0.18, 0.7, 5000);
        return;
      case "crash":
        this.metal(c.input, when, g * 0.2, 1.1, 4000);
        this.noiseHit(c.input, when, "highpass", 5000, 0.7, g * 0.3, 0.6);
        return;
      case "high-tom":
        boom(240, 190, 0.22, 1.4);
        return;
      case "mid-tom":
        boom(180, 140, 0.28, 1.4);
        return;
      case "floor-tom":
        boom(120, 92, 0.38, 1.5);
        return;
      default:
        // The rim and anything else: the analogue kit's own.
        this.analogue(c, name, when, g);
    }
  }

  private drum(c: Chain, name: string, when: number, g: number): void {
    if (name !== "guitar-tap") {
      const { voice, loaded } = this.sounding(c);
      if (loaded?.kind === "kit") {
        const buffer = loaded.hits.get(name);
        if (buffer) return this.hit(c, name, buffer, when, g);
      }
      if (voice === "drums.808") return this.drum808(c, name, when, g);
    }
    this.analogue(c, name, when, g);
  }

  /** The analogue kit, `drums.kit`. */
  private analogue(c: Chain, name: string, when: number, g: number): void {
    const ctx = this.ctx;
    // Harder hits are brighter, not only louder.
    const bright = 0.6 + 0.8 * Math.min(g / 0.6, 1);
    switch (name) {
      case "kick": {
        const gain = ctx.createGain();
        gain.connect(c.input);
        const o = ctx.createOscillator();
        o.frequency.setValueAtTime(150 * Math.min(bright, 1.2), when);
        o.frequency.exponentialRampToValueAtTime(50, when + 0.05);
        o.frequency.exponentialRampToValueAtTime(42, when + 0.4);
        gain.gain.setValueAtTime(0.0001, when);
        gain.gain.linearRampToValueAtTime(g * 1.9, when + 0.002);
        gain.gain.setTargetAtTime(0.0001, when + 0.02, 0.12);
        o.connect(gain);
        o.start(when);
        o.stop(when + 0.7);
        this.track(o, gain);
        // The beater's click.
        this.noiseHit(c.input, when, "highpass", 1800 * bright, 0.7, g * 0.5, 0.004);
        return;
      }
      case "snare": {
        const og = ctx.createGain();
        og.connect(c.input);
        for (const f of [185, 330]) {
          const o = ctx.createOscillator();
          o.type = "triangle";
          o.frequency.setValueAtTime(f * 1.15, when);
          o.frequency.exponentialRampToValueAtTime(f, when + 0.03);
          o.connect(og);
          o.start(when);
          o.stop(when + 0.3);
          this.track(o, og);
        }
        og.gain.setValueAtTime(0.0001, when);
        og.gain.linearRampToValueAtTime(g * 0.6, when + 0.001);
        og.gain.setTargetAtTime(0.0001, when + 0.001, 0.035);
        this.noiseHit(c.input, when, "bandpass", 3200 * bright, 0.6, g * 1.1, 0.06);
        this.noiseHit(c.input, when, "highpass", 7000, 0.7, g * 0.35, 0.03);
        return;
      }
      case "closed-hat": {
        // A closed hat chokes an open one still ringing.
        this.chokeOpenHat(c, when);
        this.noiseHit(c.input, when, "highpass", 7500 * Math.min(bright, 1.1), 0.8, g * 0.42, 0.018);
        this.noiseHit(c.input, when, "bandpass", 10000, 1.5, g * 0.25, 0.012);
        return;
      }
      case "open-hat": {
        const v = this.noiseHit(c.input, when, "highpass", 7000 * Math.min(bright, 1.1), 0.7, g * 0.38, 0.13);
        this.openHats.set(c, v);
        return;
      }
      case "ride":
        this.metal(c.input, when, g * 0.18, 0.35, 6000);
        this.noiseHit(c.input, when, "bandpass", 8000, 1.2, g * 0.12, 0.25);
        return;
      case "crash":
        this.metal(c.input, when, g * 0.16, 0.5, 4500);
        this.noiseHit(c.input, when, "highpass", 4000 * bright, 0.7, g * 0.4, 0.45);
        return;
      case "high-tom":
        this.tom(c, when, g, bright, 210, 0.16);
        return;
      case "mid-tom":
        this.tom(c, when, g, bright, 155, 0.2);
        return;
      case "floor-tom":
        this.tom(c, when, g, bright, 100, 0.28);
        return;
      case "guitar-tap": {
        // The flamenco golpe: a finger on the guitar's top. The wooden body
        // thumps, the nail clicks, and the strings stay still.
        const gain = ctx.createGain();
        gain.connect(c.input);
        for (const [f, level] of [[105, 1], [210, 0.45]]) {
          const o = ctx.createOscillator();
          o.type = "sine";
          o.frequency.setValueAtTime(f * 1.15, when);
          o.frequency.exponentialRampToValueAtTime(f, when + 0.015);
          const og = ctx.createGain();
          og.gain.value = level;
          o.connect(og).connect(gain);
          o.start(when);
          o.stop(when + 0.25);
          this.track(o, gain);
        }
        gain.gain.setValueAtTime(0.0001, when);
        gain.gain.linearRampToValueAtTime(g * 1.1, when + 0.002);
        gain.gain.setTargetAtTime(0.0001, when + 0.004, 0.045);
        this.noiseHit(c.input, when, "bandpass", 1400 * bright, 1.2, g * 0.9, 0.012);
        this.noiseHit(c.input, when, "highpass", 4000, 0.7, g * 0.35, 0.006);
        return;
      }
      // Brazilian percussion and the cajón, for when Manguebyte cannot play
      // them, drawn from simple parts: skins are falling sines, bells a few partials,
      // jingles and shakers filtered noise. The deep drums (alfaia, surdo,
      // zabumba, the cajón's bass) were measured against Manguebyte's kits:
      // one line of them peaks about as high as a whole kit's beat.
      case "pandeiro-thumb":
        this.tom(c, when, g * 0.9, bright, 95, 0.12);
        this.noiseHit(c.input, when + 0.004, "highpass", 6500, 0.8, g * 0.25, 0.06);
        return;
      case "pandeiro-fingers":
        this.noiseHit(c.input, when, "highpass", 7000, 0.8, g * 0.45, 0.07);
        this.noiseHit(c.input, when, "bandpass", 2400, 1.2, g * 0.15, 0.015);
        return;
      case "pandeiro-slap":
        this.noiseHit(c.input, when, "bandpass", 2200 * bright, 1.1, g * 0.9, 0.025);
        this.noiseHit(c.input, when + 0.003, "highpass", 6500, 0.8, g * 0.35, 0.08);
        return;
      case "pandeiro-muted":
        this.tom(c, when, g * 0.7, bright, 120, 0.035);
        return;
      case "zabumba-open":
        this.tom(c, when, g * 0.8, bright, 70, 0.32);
        this.noiseHit(c.input, when, "lowpass", 600, 0.7, g * 0.3, 0.03);
        return;
      case "zabumba-muted":
        this.tom(c, when, g * 0.65, bright, 80, 0.06);
        return;
      case "zabumba-stick":
        this.noiseHit(c.input, when, "bandpass", 3200, 2, g * 0.7, 0.012);
        this.ring(c, when, g * 0.25, [1500], 0.02);
        return;
      case "triangle-open":
        this.ring(c, when, g * 0.25, [2650, 5300 * 1.01, 7950 * 1.02], 1.1);
        return;
      case "triangle-closed":
        this.ring(c, when, g * 0.25, [2650, 5300 * 1.01, 7950 * 1.02], 0.05);
        return;
      case "agogo-high":
        this.ring(c, when, g * 0.35, [1050, 2650, 4100], 0.35);
        return;
      case "agogo-low":
        this.ring(c, when, g * 0.35, [720, 1830, 2900], 0.4);
        return;
      case "surdo-open":
        this.tom(c, when, g * 0.8, bright, 58, 0.55);
        return;
      case "surdo-muted":
        this.tom(c, when, g * 0.65, bright, 62, 0.08);
        return;
      case "tamborim-open":
        this.tom(c, when, g * 0.6, bright, 620, 0.06);
        this.noiseHit(c.input, when, "bandpass", 3500, 1.2, g * 0.5, 0.02);
        return;
      case "tamborim-muted":
        this.tom(c, when, g * 0.5, bright, 650, 0.02);
        this.noiseHit(c.input, when, "bandpass", 3500, 1.2, g * 0.4, 0.008);
        return;
      case "alfaia-open":
        this.tom(c, when, g * 0.8, bright, 75, 0.45);
        this.noiseHit(c.input, when, "lowpass", 900, 0.7, g * 0.35, 0.04);
        return;
      case "alfaia-muted":
        this.tom(c, when, g * 0.7, bright, 85, 0.07);
        return;
      case "gongue-open":
        this.ring(c, when, g * 0.4, [330, 790, 1270], 0.7);
        return;
      case "gongue-muted":
        this.ring(c, when, g * 0.4, [330, 790, 1270], 0.06);
        return;
      case "shaker":
        this.noiseHit(c.input, when, "bandpass", 6500, 1.5, g * 0.55, 0.035);
        return;
      case "cuica-high":
      case "cuica-low": {
        // The rod rubbed inside: a voice that slides.
        const high = name === "cuica-high";
        const o = ctx.createOscillator();
        o.type = "triangle";
        const gain = ctx.createGain();
        o.frequency.setValueAtTime(high ? 520 : 260, when);
        o.frequency.exponentialRampToValueAtTime(high ? 880 : 190, when + 0.12);
        gain.gain.setValueAtTime(0.0001, when);
        gain.gain.linearRampToValueAtTime(g * 0.5, when + 0.02);
        gain.gain.setTargetAtTime(0.0001, when + 0.08, 0.05);
        o.connect(gain).connect(c.input);
        o.start(when);
        o.stop(when + 0.4);
        this.track(o, gain);
        return;
      }
      case "cajon-bass":
        this.tom(c, when, g * 0.8, bright, 90, 0.16);
        this.noiseHit(c.input, when, "lowpass", 800, 0.7, g * 0.25, 0.02);
        return;
      case "cajon-slap":
        this.noiseHit(c.input, when, "bandpass", 2600 * bright, 1, g * 0.9, 0.04);
        this.tom(c, when, g * 0.4, bright, 380, 0.04);
        return;
      case "clap": {
        // Hands clapping: a few hands a hair apart, then the room.
        for (const [dt, level] of [[0, 0.8], [0.011, 0.7], [0.022, 1]]) {
          this.noiseHit(c.input, when + dt, "bandpass", 1100 * bright, 1.4, g * level, 0.008);
        }
        this.noiseHit(c.input, when + 0.03, "bandpass", 1300, 1.1, g * 0.5, 0.07);
        return;
      }
      case "side-stick": {
        // The stick across the rim: a dry, woody click with no snare wires.
        const gain = ctx.createGain();
        gain.connect(c.input);
        const o = ctx.createOscillator();
        o.type = "triangle";
        o.frequency.setValueAtTime(1750, when);
        o.frequency.exponentialRampToValueAtTime(1500, when + 0.02);
        o.connect(gain);
        o.start(when);
        o.stop(when + 0.1);
        this.track(o, gain);
        gain.gain.setValueAtTime(0.0001, when);
        gain.gain.linearRampToValueAtTime(g * 0.5, when + 0.001);
        gain.gain.setTargetAtTime(0.0001, when + 0.001, 0.012);
        this.noiseHit(c.input, when, "bandpass", 2600 * bright, 2.5, g * 0.9, 0.01);
        this.noiseHit(c.input, when, "bandpass", 480, 4, g * 0.6, 0.02);
        return;
      }
      default:
        this.noiseHit(c.input, when, "highpass", 6000, 0.7, g * 0.4, 0.05);
    }
  }

  /** A plucked string (Karplus-Strong), brighter when plucked harder.
   * `kind`: 0 nylon, 1 steel, 2 finger bass, 3 slap bass. */
  private pluckBuffer(note: number, bright: number, kind = 0): AudioBuffer {
    const level = Math.round(Math.min(Math.max(bright, 0), 1) * 3);
    const key = (note * 4 + level) * 4 + kind;
    const cached = this.plucks.get(key);
    if (cached) return cached;
    const rate = this.ctx.sampleRate;
    const len = Math.floor(rate * 3);
    const buf = this.ctx.createBuffer(1, len, rate);
    const d = buf.getChannelData(0);
    const period = Math.max(2, Math.round(rate / mtof(note)));
    const ring = new Float32Array(period);
    // A softer pluck starts from smoother noise.
    const smooth = Math.min(0.99, [0.25, 0.45, 0.7, 0.95][level] + [0, 0.15, -0.1, 0.3][kind]);
    let s = 0;
    for (let i = 0; i < period; i++) {
      s += smooth * (Math.random() * 2 - 1 - s);
      ring[i] = s;
    }
    const loss = [0.9965 + Math.min(0.003, period / 500000), 0.9982, 0.9978, 0.997][kind];
    const tone = [0.55, 0.8, 0.3, 0.85][kind];
    let idx = 0;
    let body = 0;
    for (let i = 0; i < len; i++) {
      const next = (idx + 1) % period;
      const v = ring[idx];
      ring[idx] = loss * (0.5 * v + 0.5 * ring[next]);
      // A gentle body low-pass.
      body += tone * (v - body);
      d[i] = body * 1.4;
      idx = next;
    }
    this.plucks.set(key, buf);
    return buf;
  }

  private note(c: Chain, note: number, when: number, dur: number, g: number, accent = false): void {
    const { voice, loaded } = this.sounding(c);
    const bright = Math.min(g / 0.6, 1);
    g *= VOICE_GAIN[voice] ?? 1;
    if (loaded?.kind === "pitched") return this.sample(c, loaded, note, when, dur, g);
    switch (voice) {
      case "guitar.nylon":
      case "synth.pluck":
        return this.pluck(c, note, when, dur, g * 1.3, bright, 0);
      case "guitar.steel":
        return this.pluck(c, note, when, dur, g * 1.2, bright, 1);
      case "keys.epiano":
        return this.epiano(c, note, when, dur, g, bright);
      case "keys.organ":
        return this.organ(c, note, when, dur, g);
      case "keys.bell":
        return this.bell(c, note, when, dur, g, bright);
      case "bass.finger":
        this.pluck(c, note, when, dur, g * 1.5, bright * 0.6, 2);
        return this.sine(c, note - 12, when, dur, g * 0.35, 0.01, 0.08);
      case "bass.slap":
        return this.slap(c, note, when, dur, g, accent);
      case "bass.808":
        return this.bass808(c, note, when, dur, g);
      case "bass.acid":
        return this.acid(c, note, when, dur, g, accent);
      case "bass.synth":
        return this.subtractive(c, note, when, dur, g, bright, { wave: "sawtooth", detune: [-7, 0, 7], sub: true });
      case "synth.saw":
        return this.subtractive(c, note, when, dur, g, bright, { wave: "sawtooth", detune: [-7, 0, 7] });
      case "synth.square":
        return this.subtractive(c, note, when, dur, g, bright, { wave: "square", detune: [-7, 0, 7] });
      case "synth.sine":
        return this.subtractive(c, note, when, dur, g, bright, { wave: "sine", detune: [0] });
      case "synth.supersaw":
        return this.subtractive(c, note, when, dur, g * 0.8, bright, {
          wave: "sawtooth",
          detune: [-28, -17, -8, 0, 8, 17, 28],
          spread: true,
        });
      case "synth.pad":
        return this.subtractive(c, note, when, dur, g, bright * 0.5, {
          wave: "sawtooth",
          detune: [-12, -4, 4, 12],
          attack: 0.6,
          release: 1.2,
          cutoff: 3,
          spread: true,
        });
      case "synth.strings":
        return this.subtractive(c, note, when, dur, g, bright * 0.7, {
          wave: "sawtooth",
          detune: [-9, 0, 9],
          attack: 0.25,
          release: 0.6,
          cutoff: 5,
          vibrato: 0.004,
          spread: true,
        });
      case "synth.brass":
        return this.subtractive(c, note, when, dur, g, bright, {
          wave: "sawtooth",
          detune: [-5, 5],
          attack: 0.07,
          release: 0.15,
          swell: true,
        });
      case "synth.lead":
        return this.subtractive(c, note, when, dur, g, bright, {
          wave: "square",
          detune: [0, 6],
          vibrato: 0.006,
          release: 0.1,
        });
      default:
        return this.subtractive(c, note, when, dur, g, bright, { wave: "triangle", detune: [-7, 0, 7] });
    }
  }

  /** A recorded note: the nearest recording, retuned; a held one loops. */
  private sample(c: Chain, v: Loaded, note: number, when: number, dur: number, g: number): void {
    const z = Sampler.zoneFor(v, note);
    if (!z) return;
    const ctx = this.ctx;
    const src = ctx.createBufferSource();
    src.buffer = z.zone.buffer;
    src.playbackRate.value = z.rate;
    const held = !!z.zone.loop;
    if (z.zone.loop) {
      src.loop = true;
      src.loopStart = z.zone.loop[0];
      src.loopEnd = z.zone.loop[1];
    }
    // Harder playing is brighter as well as louder.
    const lp = ctx.createBiquadFilter();
    lp.type = "lowpass";
    lp.frequency.value = 2500 + 16000 * Math.min(g / 0.6, 1);
    const gain = ctx.createGain();
    src.connect(lp).connect(gain).connect(c.input);
    const end = when + dur;
    const level = g * 1.5;
    if (held) {
      gain.gain.setValueAtTime(0.0001, when);
      gain.gain.linearRampToValueAtTime(level, when + 0.02);
    } else {
      gain.gain.setValueAtTime(level, when);
    }
    // A key let go: the damper stops the string; a held sound fades out.
    const release = held ? Math.max(c.release, 0.08) : 0.12;
    gain.gain.setTargetAtTime(0.0001, end, release / 3);
    const ring = held ? Infinity : (z.zone.buffer.duration - 0.01) / z.rate;
    src.start(when);
    src.stop(Math.min(end + release * 3, when + ring));
    this.track(src, gain);
  }

  private pluck(c: Chain, note: number, when: number, dur: number, level: number, bright: number, kind: number): void {
    const ctx = this.ctx;
    const end = when + dur;
    const gain = ctx.createGain();
    gain.connect(c.input);
    const src = ctx.createBufferSource();
    src.buffer = this.pluckBuffer(note, bright, kind);
    gain.gain.setValueAtTime(level, when);
    gain.gain.setTargetAtTime(0.0001, end, 0.06);
    src.connect(gain);
    src.start(when);
    src.stop(end + 0.4);
    this.track(src, gain);
  }

  /** A slap bass: the thumb on the string, or (accented) a pop, the string
   * pulled and let snap on the frets. */
  private slap(c: Chain, note: number, when: number, dur: number, g: number, pop: boolean): void {
    this.pluck(c, note, when, dur, g * (pop ? 1.9 : 1.5), pop ? 1 : 0.8, 3);
    this.sine(c, note - 12, when, dur, g * 0.3, 0.005, 0.06);
    if (pop) {
      this.noiseHit(c.input, when, "bandpass", 2800, 1.5, g * 0.9, 0.012);
      this.noiseHit(c.input, when, "highpass", 6000, 0.7, g * 0.4, 0.006);
    } else {
      // The thumb's thud on the string.
      this.noiseHit(c.input, when, "bandpass", 900, 1.2, g * 0.6, 0.015);
    }
  }

  private sine(c: Chain, note: number, when: number, dur: number, level: number, attack: number, release: number): void {
    const ctx = this.ctx;
    const gain = ctx.createGain();
    gain.connect(c.input);
    const o = ctx.createOscillator();
    o.frequency.value = mtof(note);
    o.connect(gain);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(level, when + attack);
    gain.gain.setTargetAtTime(0.0001, when + dur, release / 3);
    o.start(when);
    o.stop(when + dur + release * 3 + 0.05);
    this.track(o, gain);
  }

  /** An electric piano: a sine, its octave fading fast, and a tine. */
  private epiano(c: Chain, note: number, when: number, dur: number, g: number, bright: number): void {
    const ctx = this.ctx;
    const end = when + dur;
    const freq = mtof(note);
    const gain = ctx.createGain();
    gain.connect(c.input);
    const parts: [number, number, number][] = [
      [1, 1, 1.2],
      [2, 0.35 * (0.4 + bright), 0.35],
      [4, 0.12 * bright, 0.05],
    ];
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(g * 0.9, when + 0.004);
    gain.gain.setTargetAtTime(g * 0.35, when + 0.004, 0.6);
    gain.gain.setTargetAtTime(0.0001, end, 0.12);
    for (const [mult, level, decay] of parts) {
      const o = ctx.createOscillator();
      o.frequency.value = freq * mult;
      const og = ctx.createGain();
      og.gain.setValueAtTime(level, when);
      og.gain.setTargetAtTime(level * 0.1, when, decay);
      o.connect(og).connect(gain);
      o.start(when);
      o.stop(end + 0.8);
      this.track(o, gain);
    }
  }

  /** A drawbar organ: sines at the drawbars' footages, a slow vibrato. */
  private organ(c: Chain, note: number, when: number, dur: number, g: number): void {
    const ctx = this.ctx;
    const end = when + dur;
    const freq = mtof(note);
    const gain = ctx.createGain();
    gain.connect(c.input);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(g * 0.5, when + 0.01);
    gain.gain.setTargetAtTime(0.0001, end, 0.03);
    const lfo = ctx.createOscillator();
    lfo.frequency.value = 6.2;
    const depth = ctx.createGain();
    depth.gain.value = 4;
    lfo.connect(depth);
    lfo.start(when);
    lfo.stop(end + 0.2);
    // 16', 8', 4', 2 2/3', 2' at 8 8 6 4 4 of 8.
    for (const [mult, level] of [
      [0.5, 0.8],
      [1, 1],
      [2, 0.6],
      [3, 0.35],
      [4, 0.35],
    ]) {
      const o = ctx.createOscillator();
      o.frequency.value = freq * mult;
      depth.connect(o.detune);
      const og = ctx.createGain();
      og.gain.value = level / 3;
      o.connect(og).connect(gain);
      o.start(when);
      o.stop(end + 0.2);
      this.track(o, gain);
    }
    this.track(lfo, gain);
    // The key click.
    this.noiseHit(c.input, when, "bandpass", 3000, 1, g * 0.15, 0.004);
  }

  /** An FM bell: a sine carrier, its modulator at 3.5 times the note, the
   * brightness fading first. */
  private bell(c: Chain, note: number, when: number, dur: number, g: number, bright: number): void {
    const ctx = this.ctx;
    const freq = mtof(note);
    const decay = 1.2;
    const gain = ctx.createGain();
    gain.connect(c.input);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(g * 0.8, when + 0.003);
    gain.gain.setTargetAtTime(0.0001, when + 0.003, decay * 0.5);
    gain.gain.setTargetAtTime(0.0001, when + dur, 0.3);
    const carrier = ctx.createOscillator();
    carrier.frequency.value = freq;
    const mod = ctx.createOscillator();
    mod.frequency.value = freq * 3.5;
    const index = ctx.createGain();
    index.gain.setValueAtTime(freq * (1.5 + 3 * bright), when);
    index.gain.setTargetAtTime(freq * 0.2, when, 0.25);
    mod.connect(index).connect(carrier.frequency);
    carrier.connect(gain);
    const stop = when + Math.max(dur, decay * 3) + 0.5;
    for (const o of [carrier, mod]) {
      o.start(when);
      o.stop(stop);
      this.track(o, gain);
    }
  }

  /** An 808 bass: a sine that drops onto its note and rings. */
  private bass808(c: Chain, note: number, when: number, dur: number, g: number): void {
    const ctx = this.ctx;
    const freq = mtof(note);
    const gain = ctx.createGain();
    const shape = ctx.createWaveShaper();
    shape.curve = this.softClip();
    gain.connect(shape).connect(c.input);
    const o = ctx.createOscillator();
    o.frequency.setValueAtTime(freq * 2.2, when);
    o.frequency.exponentialRampToValueAtTime(freq, when + 0.05);
    o.connect(gain);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(g * 1.6, when + 0.003);
    gain.gain.setTargetAtTime(g * 0.9, when + 0.01, 0.4);
    gain.gain.setTargetAtTime(0.0001, when + dur, 0.08);
    o.start(when);
    o.stop(when + dur + 0.5);
    this.track(o, gain);
  }

  private clip: Float32Array<ArrayBuffer> | null = null;
  private softClip(): Float32Array<ArrayBuffer> {
    if (!this.clip) {
      const n = 1024;
      this.clip = new Float32Array(new ArrayBuffer(n * 4));
      for (let i = 0; i < n; i++) {
        const x = (i / (n - 1)) * 2 - 1;
        this.clip[i] = Math.tanh(1.8 * x) / Math.tanh(1.8);
      }
    }
    return this.clip;
  }

  /** An acid bass, after the TB-303: a saw through a resonant filter that
   * snaps shut; an accent opens it wider and louder. */
  private acid(c: Chain, note: number, when: number, dur: number, g: number, accent: boolean): void {
    const ctx = this.ctx;
    const freq = mtof(note);
    const end = when + dur;
    const filter = ctx.createBiquadFilter();
    filter.type = "lowpass";
    filter.Q.value = accent ? 16 : 11;
    const top = Math.min(freq * (accent ? 24 : 12), 12000);
    filter.frequency.setValueAtTime(top, when);
    filter.frequency.setTargetAtTime(freq * 1.5, when, accent ? 0.12 : 0.08);
    const gain = ctx.createGain();
    filter.connect(gain).connect(c.input);
    const level = g * (accent ? 0.75 : 0.5);
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(level, when + 0.003);
    gain.gain.setTargetAtTime(0.0001, end, 0.02);
    const o = ctx.createOscillator();
    o.type = "sawtooth";
    o.frequency.value = freq;
    o.connect(filter);
    o.start(when);
    o.stop(end + 0.15);
    this.track(o, gain);
  }

  /** A subtractive synth: detuned oscillators into a filter with its own
   * envelope, opening on the attack and closing over the decay. */
  private subtractive(
    c: Chain,
    note: number,
    when: number,
    dur: number,
    g: number,
    bright: number,
    o: {
      wave: OscillatorType;
      detune: number[];
      sub?: boolean;
      attack?: number;
      release?: number;
      /** The filter's resting cutoff, as a multiple of the note. */
      cutoff?: number;
      vibrato?: number;
      /** Brass: the filter swells open over the attack. */
      swell?: boolean;
      /** Spread the detuned oscillators across the stereo field. */
      spread?: boolean;
    },
  ): void {
    const ctx = this.ctx;
    const end = when + dur;
    const freq = mtof(note);
    const attack = Math.max(o.attack ?? c.attack, 0.002);
    const release = o.release ?? c.release;
    const gain = ctx.createGain();
    gain.connect(c.input);
    const filter = ctx.createBiquadFilter();
    filter.type = "lowpass";
    filter.Q.value = 2;
    const rest = Math.min(freq * (o.cutoff ?? 2 + 4 * bright), 18000);
    const peak = Math.min(freq * (3 + 10 * bright), 18000);
    if (o.swell) {
      filter.frequency.setValueAtTime(freq, when);
      filter.frequency.linearRampToValueAtTime(peak, when + attack * 2);
      filter.frequency.setTargetAtTime(rest * 1.5, when + attack * 2, 0.3);
    } else {
      filter.frequency.setValueAtTime(Math.min(freq * 2, 18000), when);
      filter.frequency.linearRampToValueAtTime(peak, when + Math.max(attack, 0.01));
      filter.frequency.setTargetAtTime(rest, when + attack, 0.25);
    }
    filter.connect(gain);
    const level = o.wave === "sine" || o.wave === "triangle" ? g : g * 0.42;
    gain.gain.setValueAtTime(0.0001, when);
    gain.gain.linearRampToValueAtTime(level, when + attack);
    gain.gain.setTargetAtTime(level * 0.75, when + attack, 0.15);
    gain.gain.setTargetAtTime(0.0001, end, Math.max(release / 3, 0.01));
    const stop = end + release * 2 + 0.05;
    let lfoGain: GainNode | null = null;
    if (o.vibrato) {
      const lfo = ctx.createOscillator();
      lfo.frequency.value = 5.5;
      lfoGain = ctx.createGain();
      lfoGain.gain.setValueAtTime(0, when);
      lfoGain.gain.linearRampToValueAtTime(o.vibrato * 1200, when + 0.3);
      lfo.connect(lfoGain);
      lfo.start(when);
      lfo.stop(stop);
      this.track(lfo, gain);
    }
    o.detune.forEach((cents, i) => {
      const osc = ctx.createOscillator();
      osc.type = o.wave;
      osc.frequency.value = freq;
      osc.detune.value = cents;
      if (lfoGain) lfoGain.connect(osc.detune);
      const og = ctx.createGain();
      og.gain.value = 1 / o.detune.length;
      if (o.spread && o.detune.length > 1) {
        const pan = ctx.createStereoPanner();
        pan.pan.value = (i / (o.detune.length - 1)) * 1.4 - 0.7;
        osc.connect(og).connect(pan).connect(filter);
      } else {
        osc.connect(og).connect(filter);
      }
      osc.start(when);
      osc.stop(stop);
      this.track(osc, gain);
    });
    // Basses get a sine an octave below for weight.
    if (o.sub ?? note < 52) {
      const sub = ctx.createOscillator();
      sub.frequency.value = freq / 2;
      const sg = ctx.createGain();
      sg.gain.value = 0.5;
      sub.connect(sg).connect(gain);
      sub.start(when);
      sub.stop(stop);
      this.track(sub, gain);
    }
  }

  /** Silences everything that sounds or is scheduled. */
  /** Whether what plays is being recorded. */
  get recording(): boolean {
    return this.recorder !== null;
  }

  /** Starts recording everything that reaches the speakers, Manguebyte
   * and the stand-in alike. False when this browser cannot record. */
  startRecording(): boolean {
    if (this.recorder || typeof MediaRecorder === "undefined") return false;
    const dest = this.ctx.createMediaStreamDestination();
    this.output.connect(dest);
    const type = ["audio/webm;codecs=opus", "audio/webm", "audio/ogg;codecs=opus", "audio/mp4"].find((t) =>
      MediaRecorder.isTypeSupported(t),
    );
    const rec = new MediaRecorder(dest.stream, type ? { mimeType: type } : undefined);
    const chunks: Blob[] = [];
    rec.ondataavailable = (e) => {
      if (e.data.size > 0) chunks.push(e.data);
    };
    rec.start(1000);
    this.recorder = { rec, dest, chunks };
    return true;
  }

  /** Stops recording: the recording as the browser made it, and as a WAV
   * file when the browser can read its own recording back. */
  async stopRecording(): Promise<{ recorded: Blob; wav: Blob | null } | null> {
    const r = this.recorder;
    if (!r) return null;
    this.recorder = null;
    await new Promise<void>((done) => {
      r.rec.onstop = () => done();
      r.rec.stop();
    });
    this.output.disconnect(r.dest);
    const recorded = new Blob(r.chunks, { type: r.rec.mimeType || "audio/webm" });
    let wav: Blob | null = null;
    try {
      wav = encodeWav(await this.ctx.decodeAudioData(await recorded.arrayBuffer()));
    } catch {
      // This browser cannot read its own recording: it is offered as made.
    }
    return { recorded, wav };
  }

  allOff(): void {
    const now = this.ctx.currentTime;
    for (const v of this.voices) {
      v.gain.gain.cancelScheduledValues(now);
      v.gain.gain.setTargetAtTime(0, now, 0.01);
      try {
        v.src.stop(now + 0.05);
      } catch {
        // Not started yet: stopping before the start is allowed to throw.
      }
    }
    this.voices.clear();
    // Manguebyte's parts: what is scheduled dropped, what sounds let go
    // without a click.
    const engine = this.mbLive;
    for (const c of this.chains.values()) {
      for (const part of [c.mb, c.perc]) {
        if (engine && part) {
          engine.cancel(part.index, now);
          engine.allNotesOff(part.index, now);
        }
      }
    }
  }
}
