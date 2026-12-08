// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The voices a part can play, by code: `bass: bass.slap -> reverb`.
//!
//! One list serves the checker (an unknown voice is reported, with the
//! closest code) and the editor's Sounds panel. Synthesized voices are made
//! in the browser; sampled ones play recordings from the Versilian Community
//! Sample Library (CC0), or recorded for Aratu (`drums.alesson`, CC0),
//! fetched the first time a piece uses them.

use crate::diag::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Drums,
    Keys,
    Mallets,
    Plucked,
    Bass,
    Winds,
    Synth,
    /// Bowed strings.
    Strings,
    /// Sung voices.
    Voices,
}

impl Family {
    pub const ALL: [Family; 9] = [
        Family::Drums,
        Family::Keys,
        Family::Mallets,
        Family::Plucked,
        Family::Strings,
        Family::Bass,
        Family::Winds,
        Family::Voices,
        Family::Synth,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Family::Drums => "drums",
            Family::Keys => "keys",
            Family::Mallets => "mallets",
            Family::Plucked => "plucked",
            Family::Bass => "bass",
            Family::Winds => "winds",
            Family::Synth => "synth",
            Family::Strings => "strings",
            Family::Voices => "voices",
        }
    }

    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Family::Drums, Lang::Pt) => "Baterias",
            (Family::Drums, Lang::Es) => "Baterías",
            (Family::Drums, Lang::En) => "Drum kits",
            (Family::Keys, Lang::Pt) => "Teclados",
            (Family::Keys, Lang::Es) => "Teclados",
            (Family::Keys, Lang::En) => "Keyboards",
            (Family::Mallets, Lang::Pt) => "Teclados de percussão e sinos",
            (Family::Mallets, Lang::Es) => "Láminas y campanas",
            (Family::Mallets, Lang::En) => "Mallets and bells",
            (Family::Plucked, Lang::Pt) => "Cordas dedilhadas",
            (Family::Plucked, Lang::Es) => "Cuerdas pulsadas",
            (Family::Plucked, Lang::En) => "Plucked strings",
            (Family::Bass, Lang::Pt) => "Baixos",
            (Family::Bass, Lang::Es) => "Bajos",
            (Family::Bass, Lang::En) => "Basses",
            (Family::Winds, Lang::Pt) => "Sopros",
            (Family::Winds, Lang::Es) => "Vientos",
            (Family::Winds, Lang::En) => "Winds",
            (Family::Synth, Lang::Pt) => "Sintetizadores",
            (Family::Synth, Lang::Es) => "Sintetizadores",
            (Family::Synth, Lang::En) => "Synthesizers",
            (Family::Strings, Lang::Pt) => "Cordas friccionadas",
            (Family::Strings, Lang::Es) => "Cuerdas frotadas",
            (Family::Strings, Lang::En) => "Bowed strings",
            (Family::Voices, Lang::Pt) => "Vozes",
            (Family::Voices, Lang::Es) => "Voces",
            (Family::Voices, Lang::En) => "Voices",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Made in the browser: nothing to fetch.
    Synthesized,
    /// Recordings, fetched the first time a piece uses the voice.
    Sampled,
}

#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub code: &'static str,
    pub family: Family,
    pub source: Source,
    /// The name in Portuguese, Spanish and English.
    names: [&'static str; 3],
    /// A short example to hear it, in Aratu: one bar.
    pub demo: &'static str,
}

impl Voice {
    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Pt => self.names[0],
            Lang::Es => self.names[1],
            Lang::En => self.names[2],
        }
    }
}

const fn v(
    code: &'static str,
    family: Family,
    source: Source,
    names: [&'static str; 3],
    demo: &'static str,
) -> Voice {
    Voice {
        code,
        family,
        source,
        names,
        demo,
    }
}

use Family::*;
use Source::*;

const BEAT: &str = "hh = cc cc co cc\nbd = b - bb -\nsd = - s - S";
const CHORD: &str = "| c4 e4 g4 [c5 g4] |";
const RUN: &str = "| c4 e4 g4 c5 |";
const LOW: &str = "| c2 _ g2 c3 |";
const LONG: &str = "| c4 _ g4 _ |";
const LEAD: &str = "| c5 _ g4 c5 |";
const PAD: &str = "| [c4 e4 g4] _ _ _ |";
const STAB: &str = "| [c4 e4 g4] - [c4 e4 g4] - |";
const HIT: &str = "| c4 _ _ _ |";
const FOUR: &str = "hh = -c -c -c -c\nbd = b b b b\nclap = - p - p";
const TRAP: &str = "hh = cccc cccc cccc cccc\nbd = b - - b\nclap = - p - p";
/// For the instruments that start above middle C (the xylophone from G4, the
/// alto recorder from F4): they play at the pitch written.
const HIGH: &str = "| c5 e5 g5 c6 |";
const SLAP: &str = "| e2 E3 e2 E3 |";
const ACID: &str = "| c2 c3 c2 eb2 |";
const GONG: &str = "| c3 _ _ _ |";
/// The Brazilian kits: their own percussion, on top of the kit.
const SAMBA: &str = "surdo = m O m O
tamborim = o-oo -oo- o-oo -oo-
pandeiro = pdtd pdtd pdtd pdtd
shaker = Ssss Ssss Ssss Ssss";
const BAIAO: &str = "zabumba = | o - -o m |
triangle = fo fo fo fo
agogo = a g ag -";
const MARACATU: &str = "alfaia = o m o m
gongue = o - o o
sd = - - s -";
const BOSSA: &str = "bd = b - b -
sd = - - s s
hh = cc cc cc cc";

pub const VOICES: &[Voice] = &[
    v(
        "drums.kit",
        Drums,
        Synthesized,
        ["Bateria analógica", "Batería analógica", "Analogue kit"],
        BEAT,
    ),
    v(
        "drums.808",
        Drums,
        Synthesized,
        ["Bateria 808", "Batería 808", "808 kit"],
        BEAT,
    ),
    v(
        "drums.acoustic",
        Drums,
        Sampled,
        ["Bateria acústica", "Batería acústica", "Acoustic kit"],
        BEAT,
    ),
    v(
        "drums.alesson",
        Drums,
        Sampled,
        [
            "Bateria gravada do Alesson",
            "Batería grabada de Alesson",
            "Alesson's recorded kit",
        ],
        BEAT,
    ),
    v(
        "piano.grand",
        Keys,
        Sampled,
        ["Piano de cauda", "Piano de cola", "Grand piano"],
        CHORD,
    ),
    v(
        "piano.upright",
        Keys,
        Sampled,
        ["Piano de armário", "Piano vertical", "Upright piano"],
        CHORD,
    ),
    v(
        "keys.epiano",
        Keys,
        Synthesized,
        ["Piano elétrico", "Piano eléctrico", "Electric piano"],
        CHORD,
    ),
    v(
        "keys.organ",
        Keys,
        Synthesized,
        ["Órgão elétrico", "Órgano eléctrico", "Drawbar organ"],
        LONG,
    ),
    v(
        "keys.harpsichord",
        Keys,
        Sampled,
        ["Cravo", "Clave", "Harpsichord"],
        RUN,
    ),
    v(
        "organ.pipe",
        Keys,
        Sampled,
        ["Órgão de tubos", "Órgano de tubos", "Pipe organ"],
        LONG,
    ),
    v(
        "mallets.marimba",
        Mallets,
        Sampled,
        ["Marimba", "Marimba", "Marimba"],
        RUN,
    ),
    v(
        "mallets.vibraphone",
        Mallets,
        Sampled,
        ["Vibrafone", "Vibráfono", "Vibraphone"],
        RUN,
    ),
    v(
        "mallets.xylophone",
        Mallets,
        Sampled,
        ["Xilofone", "Xilófono", "Xylophone"],
        HIGH,
    ),
    v(
        "mallets.glockenspiel",
        Mallets,
        Sampled,
        ["Glockenspiel", "Glockenspiel", "Glockenspiel"],
        "| c6 e6 g6 c7 |",
    ),
    v(
        "mallets.kalimba",
        Mallets,
        Sampled,
        ["Kalimba", "Kalimba", "Kalimba"],
        RUN,
    ),
    v(
        "bells.tubular",
        Mallets,
        Sampled,
        ["Sinos tubulares", "Campanas tubulares", "Tubular bells"],
        LONG,
    ),
    v(
        "keys.bell",
        Mallets,
        Synthesized,
        ["Sino FM", "Campana FM", "FM bell"],
        RUN,
    ),
    v(
        "guitar.nylon",
        Plucked,
        Synthesized,
        ["Violão de nylon", "Guitarra de nylon", "Nylon guitar"],
        CHORD,
    ),
    v(
        "guitar.steel",
        Plucked,
        Synthesized,
        ["Violão de aço", "Guitarra de acero", "Steel guitar"],
        CHORD,
    ),
    v("harp", Plucked, Sampled, ["Harpa", "Arpa", "Harp"], RUN),
    v(
        "bass.synth",
        Bass,
        Synthesized,
        ["Baixo sintetizado", "Bajo sintetizado", "Synth bass"],
        LOW,
    ),
    v(
        "bass.finger",
        Bass,
        Synthesized,
        ["Baixo de dedo", "Bajo con dedos", "Finger bass"],
        LOW,
    ),
    v(
        "bass.slap",
        Bass,
        Synthesized,
        ["Baixo slap", "Bajo slap", "Slap bass"],
        "| e2 E3 e2 E3 |",
    ),
    v(
        "bass.808",
        Bass,
        Synthesized,
        ["Baixo 808", "Bajo 808", "808 bass"],
        LOW,
    ),
    v(
        "bass.acid",
        Bass,
        Synthesized,
        ["Baixo ácido", "Bajo ácido", "Acid bass"],
        "| c2 c3 c2 eb2 |",
    ),
    v(
        "sax.tenor",
        Winds,
        Sampled,
        ["Sax tenor", "Saxo tenor", "Tenor sax"],
        LONG,
    ),
    v(
        "harmonica",
        Winds,
        Sampled,
        ["Gaita", "Armónica", "Harmonica"],
        LONG,
    ),
    v(
        "recorder.alto",
        Winds,
        Sampled,
        ["Flauta doce", "Flauta dulce", "Recorder"],
        HIGH,
    ),
    v(
        "synth.saw",
        Synth,
        Synthesized,
        ["Dente de serra", "Diente de sierra", "Saw"],
        LONG,
    ),
    v(
        "synth.square",
        Synth,
        Synthesized,
        ["Onda quadrada", "Onda cuadrada", "Square"],
        LONG,
    ),
    v(
        "synth.triangle",
        Synth,
        Synthesized,
        ["Onda triangular", "Onda triangular", "Triangle"],
        LONG,
    ),
    v(
        "synth.sine",
        Synth,
        Synthesized,
        ["Senoide", "Senoidal", "Sine"],
        LONG,
    ),
    v(
        "synth.pluck",
        Synth,
        Synthesized,
        ["Corda sintética", "Cuerda sintética", "Pluck"],
        RUN,
    ),
    v(
        "synth.supersaw",
        Synth,
        Synthesized,
        ["Supersaw", "Supersaw", "Supersaw"],
        CHORD,
    ),
    v(
        "synth.pad",
        Synth,
        Synthesized,
        ["Pad", "Pad", "Pad"],
        "| [c4 e4 g4] _ _ _ |",
    ),
    v(
        "synth.strings",
        Synth,
        Synthesized,
        ["Cordas sintéticas", "Cuerdas sintéticas", "Synth strings"],
        "| [c4 e4 g4] _ _ _ |",
    ),
    v(
        "synth.brass",
        Synth,
        Synthesized,
        ["Metais sintéticos", "Metales sintéticos", "Synth brass"],
        LONG,
    ),
    v(
        "synth.lead",
        Synth,
        Synthesized,
        ["Solo", "Solista", "Lead"],
        RUN,
    ),
    // Manguebyte's wave 5e: drum kits, the modelled instruments and the
    // poly synth's presets.
    v(
        "drums.909",
        Drums,
        Synthesized,
        ["Bateria 909", "Batería 909", "909 kit"],
        BEAT,
    ),
    v(
        "drums.606",
        Drums,
        Synthesized,
        ["Bateria 606", "Batería 606", "606 kit"],
        BEAT,
    ),
    v(
        "drums.cr78",
        Drums,
        Synthesized,
        ["Bateria CR-78", "Batería CR-78", "CR-78 kit"],
        BEAT,
    ),
    v(
        "drums.trap",
        Drums,
        Synthesized,
        ["Bateria de trap", "Batería de trap", "Trap kit"],
        TRAP,
    ),
    v(
        "drums.techno",
        Drums,
        Synthesized,
        ["Bateria de techno", "Batería de techno", "Techno kit"],
        FOUR,
    ),
    v(
        "drums.house",
        Drums,
        Synthesized,
        ["Bateria de house", "Batería de house", "House kit"],
        FOUR,
    ),
    v(
        "drums.dnb",
        Drums,
        Synthesized,
        [
            "Bateria de drum and bass",
            "Batería de drum and bass",
            "Drum and bass kit",
        ],
        BEAT,
    ),
    v(
        "drums.lofi",
        Drums,
        Synthesized,
        ["Bateria lo-fi", "Batería lo-fi", "Lo-fi kit"],
        BEAT,
    ),
    v(
        "drums.modeled",
        Drums,
        Synthesized,
        [
            "Bateria acústica modelada",
            "Batería acústica modelada",
            "Modelled acoustic kit",
        ],
        BEAT,
    ),
    v(
        "mallets.celesta",
        Mallets,
        Synthesized,
        ["Celesta", "Celesta", "Celesta"],
        "| c5 e5 g5 c6 |",
    ),
    v(
        "mallets.steelpan",
        Mallets,
        Synthesized,
        ["Steel pan", "Steel pan", "Steel pan"],
        RUN,
    ),
    v(
        "strings.violin",
        Strings,
        Synthesized,
        ["Violino", "Violín", "Violin"],
        "| g4 _ d5 _ |",
    ),
    v(
        "strings.viola",
        Strings,
        Synthesized,
        ["Viola", "Viola", "Viola"],
        "| c4 _ g4 _ |",
    ),
    v(
        "strings.cello",
        Strings,
        Synthesized,
        ["Violoncelo", "Violonchelo", "Cello"],
        "| c3 _ g3 _ |",
    ),
    v(
        "strings.bass",
        Strings,
        Synthesized,
        ["Contrabaixo", "Contrabajo", "Double bass"],
        "| c2 _ g2 _ |",
    ),
    v(
        "strings.section",
        Strings,
        Synthesized,
        ["Naipe de cordas", "Sección de cuerdas", "String section"],
        "| [c4 e4 g4] _ _ _ |",
    ),
    v(
        "strings.violin_pizz",
        Strings,
        Synthesized,
        [
            "Violino em pizzicato",
            "Violín en pizzicato",
            "Violin pizzicato",
        ],
        "| c5 e5 g5 c6 |",
    ),
    v(
        "strings.cello_pizz",
        Strings,
        Synthesized,
        [
            "Violoncelo em pizzicato",
            "Violonchelo en pizzicato",
            "Cello pizzicato",
        ],
        "| c3 e3 g3 c4 |",
    ),
    v(
        "strings.bass_pizz",
        Strings,
        Synthesized,
        [
            "Contrabaixo em pizzicato",
            "Contrabajo en pizzicato",
            "Double bass pizzicato",
        ],
        LOW,
    ),
    v(
        "flute",
        Winds,
        Synthesized,
        ["Flauta transversal", "Flauta traversa", "Flute"],
        "| c5 e5 g5 c6 |",
    ),
    v(
        "clarinet",
        Winds,
        Synthesized,
        ["Clarinete", "Clarinete", "Clarinet"],
        RUN,
    ),
    v(
        "sax",
        Winds,
        Synthesized,
        [
            "Saxofone modelado",
            "Saxofón modelado",
            "Modelled saxophone",
        ],
        LONG,
    ),
    v(
        "trumpet",
        Winds,
        Synthesized,
        ["Trompete", "Trompeta", "Trumpet"],
        "| c5 _ g4 _ |",
    ),
    v(
        "trombone",
        Winds,
        Synthesized,
        ["Trombone", "Trombón", "Trombone"],
        "| c3 _ g3 _ |",
    ),
    v(
        "choir.aah",
        Voices,
        Synthesized,
        ["Coro em \"a\"", "Coro en \"a\"", "\"Aah\" choir"],
        "| [c4 e4 g4] _ _ _ |",
    ),
    v(
        "choir.ooh",
        Voices,
        Synthesized,
        ["Coro em \"u\"", "Coro en \"u\"", "\"Ooh\" choir"],
        "| [c4 e4 g4] _ _ _ |",
    ),
    v(
        "voice.solo",
        Voices,
        Synthesized,
        ["Voz solo", "Voz solista", "Solo voice"],
        "| c4 _ e4 g4 |",
    ),
    v(
        "poly.moog_bass",
        Bass,
        Synthesized,
        ["Baixo Moog", "Bajo Moog", "Moog bass"],
        LOW,
    ),
    v(
        "poly.reese",
        Bass,
        Synthesized,
        ["Baixo Reese", "Bajo Reese", "Reese bass"],
        LOW,
    ),
    v(
        "poly.wobble_bass",
        Bass,
        Synthesized,
        ["Baixo wobble", "Bajo wobble", "Wobble bass"],
        LOW,
    ),
    v(
        "poly.deep_sub",
        Bass,
        Synthesized,
        ["Subgrave", "Subgrave", "Deep sub"],
        LOW,
    ),
    v(
        "poly.fm_growl",
        Bass,
        Synthesized,
        ["Rosnado FM", "Gruñido FM", "FM growl"],
        LOW,
    ),
    v(
        "poly.house_organ_bass",
        Bass,
        Synthesized,
        [
            "Baixo de órgão house",
            "Bajo de órgano house",
            "House organ bass",
        ],
        LOW,
    ),
    v(
        "poly.acid_line",
        Bass,
        Synthesized,
        ["Linha ácida", "Línea ácida", "Acid line"],
        LOW,
    ),
    v(
        "poly.garage_square",
        Bass,
        Synthesized,
        [
            "Baixo quadrado garage",
            "Bajo cuadrado garage",
            "Garage square bass",
        ],
        LOW,
    ),
    v(
        "poly.wavetable_growl",
        Bass,
        Synthesized,
        ["Rosnado wavetable", "Gruñido wavetable", "Wavetable growl"],
        LOW,
    ),
    v(
        "poly.synthpop_bass",
        Bass,
        Synthesized,
        ["Baixo synthpop", "Bajo synthpop", "Synthpop bass"],
        LOW,
    ),
    v(
        "poly.funk_bass",
        Bass,
        Synthesized,
        ["Baixo funk", "Bajo funk", "Funk bass"],
        LOW,
    ),
    v(
        "poly.808_glide",
        Bass,
        Synthesized,
        ["808 deslizante", "808 deslizante", "808 glide"],
        LOW,
    ),
    v(
        "poly.rolling_bass",
        Bass,
        Synthesized,
        ["Baixo rolante", "Bajo rodante", "Rolling bass"],
        LOW,
    ),
    v(
        "poly.rubber_bass",
        Bass,
        Synthesized,
        ["Baixo de borracha", "Bajo de goma", "Rubber bass"],
        LOW,
    ),
    v(
        "poly.talking_bass",
        Bass,
        Synthesized,
        ["Baixo falante", "Bajo parlante", "Talking bass"],
        LOW,
    ),
    v(
        "poly.trance_supersaw",
        Synth,
        Synthesized,
        [
            "Supersaw de trance",
            "Supersaw de trance",
            "Trance supersaw",
        ],
        LEAD,
    ),
    v(
        "poly.square_lead",
        Synth,
        Synthesized,
        ["Solo quadrado", "Solista cuadrado", "Square lead"],
        LEAD,
    ),
    v(
        "poly.sync_lead",
        Synth,
        Synthesized,
        ["Solo sync", "Solista sync", "Sync lead"],
        LEAD,
    ),
    v(
        "poly.chiptune",
        Synth,
        Synthesized,
        ["Chiptune", "Chiptune", "Chiptune"],
        LEAD,
    ),
    v(
        "poly.hoover",
        Synth,
        Synthesized,
        ["Hoover", "Hoover", "Hoover"],
        LEAD,
    ),
    v(
        "poly.mono_saw_lead",
        Synth,
        Synthesized,
        [
            "Solo dente de serra",
            "Solista diente de sierra",
            "Mono saw lead",
        ],
        LEAD,
    ),
    v(
        "poly.whistle_lead",
        Synth,
        Synthesized,
        ["Solo assobio", "Solista silbido", "Whistle lead"],
        LEAD,
    ),
    v(
        "poly.digital_lead",
        Synth,
        Synthesized,
        ["Solo digital", "Solista digital", "Digital lead"],
        LEAD,
    ),
    v(
        "poly.talking_lead",
        Synth,
        Synthesized,
        ["Solo falante", "Solista parlante", "Talking lead"],
        LEAD,
    ),
    v(
        "poly.screamer",
        Synth,
        Synthesized,
        ["Grito", "Grito", "Screamer"],
        LEAD,
    ),
    v(
        "poly.future_lead",
        Synth,
        Synthesized,
        ["Solo future", "Solista future", "Future lead"],
        LEAD,
    ),
    v(
        "poly.warm_analog_pad",
        Synth,
        Synthesized,
        [
            "Pad analógico quente",
            "Pad analógico cálido",
            "Warm analog pad",
        ],
        PAD,
    ),
    v(
        "poly.string_machine",
        Synth,
        Synthesized,
        ["String machine", "String machine", "String machine"],
        PAD,
    ),
    v(
        "poly.glass_pad",
        Synth,
        Synthesized,
        ["Pad de vidro", "Pad de cristal", "Glass pad"],
        PAD,
    ),
    v(
        "poly.dark_drone",
        Synth,
        Synthesized,
        ["Drone escuro", "Drone oscuro", "Dark drone"],
        PAD,
    ),
    v(
        "poly.choir_pad",
        Synth,
        Synthesized,
        ["Pad de coro", "Pad de coro", "Choir pad"],
        PAD,
    ),
    v(
        "poly.formant_pad",
        Synth,
        Synthesized,
        ["Pad de formantes", "Pad de formantes", "Formant pad"],
        PAD,
    ),
    v(
        "poly.pwm_pad",
        Synth,
        Synthesized,
        ["Pad PWM", "Pad PWM", "PWM pad"],
        PAD,
    ),
    v(
        "poly.shimmer_pad",
        Synth,
        Synthesized,
        ["Pad cintilante", "Pad brillante", "Shimmer pad"],
        PAD,
    ),
    v(
        "poly.evolving_spectra",
        Synth,
        Synthesized,
        [
            "Espectro em movimento",
            "Espectro en movimiento",
            "Evolving spectra",
        ],
        PAD,
    ),
    v(
        "poly.soft_sine_pad",
        Synth,
        Synthesized,
        ["Pad senoidal suave", "Pad senoidal suave", "Soft sine pad"],
        PAD,
    ),
    v(
        "poly.comb_wash",
        Synth,
        Synthesized,
        ["Lavagem em pente", "Lavado en peine", "Comb wash"],
        PAD,
    ),
    v(
        "poly.sweep_pad",
        Synth,
        Synthesized,
        ["Pad varredura", "Pad de barrido", "Sweep pad"],
        PAD,
    ),
    v(
        "poly.house_pluck",
        Synth,
        Synthesized,
        ["Pluck house", "Pluck house", "House pluck"],
        RUN,
    ),
    v(
        "poly.bell_pluck",
        Synth,
        Synthesized,
        ["Pluck de sino", "Pluck de campana", "Bell pluck"],
        RUN,
    ),
    v(
        "poly.marimba",
        Synth,
        Synthesized,
        ["Marimba sintética", "Marimba sintética", "Synth marimba"],
        RUN,
    ),
    v(
        "poly.plucked_string",
        Synth,
        Synthesized,
        ["Corda pinçada", "Cuerda pulsada", "Plucked string"],
        RUN,
    ),
    v(
        "poly.future_pluck",
        Synth,
        Synthesized,
        ["Pluck future", "Pluck future", "Future pluck"],
        RUN,
    ),
    v(
        "poly.glass_pluck",
        Synth,
        Synthesized,
        ["Pluck de vidro", "Pluck de cristal", "Glass pluck"],
        RUN,
    ),
    v(
        "poly.trance_pluck",
        Synth,
        Synthesized,
        ["Pluck de trance", "Pluck de trance", "Trance pluck"],
        RUN,
    ),
    v(
        "poly.pizzicato",
        Synth,
        Synthesized,
        [
            "Pizzicato sintético",
            "Pizzicato sintético",
            "Synth pizzicato",
        ],
        RUN,
    ),
    v(
        "poly.kalimba",
        Synth,
        Synthesized,
        ["Kalimba sintética", "Kalimba sintética", "Synth kalimba"],
        RUN,
    ),
    v(
        "poly.polysynth_piano",
        Keys,
        Synthesized,
        [
            "Piano polissintetizado",
            "Piano polisintetizado",
            "Polysynth piano",
        ],
        CHORD,
    ),
    v(
        "poly.clavinet",
        Keys,
        Synthesized,
        ["Clavinete", "Clavinet", "Clavinet"],
        CHORD,
    ),
    v(
        "poly.fm_electric_piano",
        Keys,
        Synthesized,
        [
            "Piano elétrico FM",
            "Piano eléctrico FM",
            "FM electric piano",
        ],
        CHORD,
    ),
    v(
        "poly.drawbar_organ",
        Keys,
        Synthesized,
        ["Órgão de drawbar", "Órgano de drawbar", "Drawbar organ"],
        CHORD,
    ),
    v(
        "poly.juno_keys",
        Keys,
        Synthesized,
        ["Teclado Juno", "Teclado Juno", "Juno keys"],
        CHORD,
    ),
    v(
        "poly.wurly",
        Keys,
        Synthesized,
        ["Wurlitzer", "Wurlitzer", "Wurly"],
        CHORD,
    ),
    v(
        "poly.vibraphone",
        Keys,
        Synthesized,
        [
            "Vibrafone sintético",
            "Vibráfono sintético",
            "Synth vibraphone",
        ],
        CHORD,
    ),
    v(
        "poly.synth_brass",
        Synth,
        Synthesized,
        ["Metais sintéticos", "Metales sintéticos", "Synth brass"],
        STAB,
    ),
    v(
        "poly.brass_stab",
        Synth,
        Synthesized,
        ["Ataque de metais", "Golpe de metales", "Brass stab"],
        STAB,
    ),
    v(
        "poly.jump_brass",
        Synth,
        Synthesized,
        ["Metais de jump", "Metales de jump", "Jump brass"],
        STAB,
    ),
    v(
        "poly.rave_chord_stab",
        Synth,
        Synthesized,
        ["Acorde de rave", "Acorde de rave", "Rave chord stab"],
        STAB,
    ),
    v(
        "poly.soft_horns",
        Synth,
        Synthesized,
        ["Trompas suaves", "Trompas suaves", "Soft horns"],
        PAD,
    ),
    v(
        "poly.fanfare",
        Synth,
        Synthesized,
        ["Fanfarra", "Fanfarria", "Fanfare"],
        STAB,
    ),
    v(
        "poly.riser",
        Synth,
        Synthesized,
        ["Subida", "Subida", "Riser"],
        HIT,
    ),
    v(
        "poly.downlifter",
        Synth,
        Synthesized,
        ["Descida", "Bajada", "Downlifter"],
        HIT,
    ),
    v(
        "poly.noise_sweep",
        Synth,
        Synthesized,
        ["Varredura de ruído", "Barrido de ruido", "Noise sweep"],
        HIT,
    ),
    v(
        "poly.laser_zap",
        Synth,
        Synthesized,
        ["Laser", "Láser", "Laser zap"],
        HIT,
    ),
    v(
        "poly.random_bleeps",
        Synth,
        Synthesized,
        ["Bipes aleatórios", "Pitidos aleatorios", "Random bleeps"],
        HIT,
    ),
    v(
        "poly.wind",
        Synth,
        Synthesized,
        ["Vento", "Viento", "Wind"],
        HIT,
    ),
    v(
        "poly.impact_boom",
        Synth,
        Synthesized,
        ["Impacto", "Impacto", "Impact boom"],
        HIT,
    ),
    v(
        "poly.siren",
        Synth,
        Synthesized,
        ["Sirene", "Sirena", "Siren"],
        HIT,
    ),
    v(
        "drums.808_boom",
        Drums,
        Synthesized,
        ["Bateria 808 grave", "Batería 808 grave", "Deep 808 kit"],
        BEAT,
    ),
    v(
        "drums.909_punch",
        Drums,
        Synthesized,
        [
            "Bateria 909 com punch",
            "Batería 909 con punch",
            "Punchy 909 kit",
        ],
        BEAT,
    ),
    v(
        "drums.trap_dark",
        Drums,
        Synthesized,
        [
            "Bateria trap sombria",
            "Batería trap oscura",
            "Dark trap kit",
        ],
        TRAP,
    ),
    v(
        "drums.lofi_tape",
        Drums,
        Synthesized,
        [
            "Bateria lo-fi em fita",
            "Batería lo-fi en cinta",
            "Tape lo-fi kit",
        ],
        BEAT,
    ),
    v(
        "drums.industrial",
        Drums,
        Synthesized,
        ["Bateria industrial", "Batería industrial", "Industrial kit"],
        FOUR,
    ),
    v(
        "drums.synthwave",
        Drums,
        Synthesized,
        ["Bateria synthwave", "Batería synthwave", "Synthwave kit"],
        BEAT,
    ),
    v(
        "drums.jazz",
        Drums,
        Synthesized,
        ["Bateria de jazz", "Batería de jazz", "Jazz kit"],
        BEAT,
    ),
    v(
        "drums.rock",
        Drums,
        Synthesized,
        ["Bateria de rock", "Batería de rock", "Rock kit"],
        BEAT,
    ),
    v(
        "drums.funk",
        Drums,
        Synthesized,
        ["Bateria de funk", "Batería de funk", "Funk kit"],
        BEAT,
    ),
    v(
        "drums.brushes",
        Drums,
        Synthesized,
        [
            "Bateria com vassourinhas",
            "Batería con escobillas",
            "Brushes kit",
        ],
        BEAT,
    ),
    v(
        "drums.samba",
        Drums,
        Synthesized,
        ["Bateria de samba", "Batería de samba", "Samba kit"],
        SAMBA,
    ),
    v(
        "drums.baiao",
        Drums,
        Synthesized,
        ["Bateria de baião", "Batería de baião", "Baião kit"],
        BAIAO,
    ),
    v(
        "drums.maracatu",
        Drums,
        Synthesized,
        ["Bateria de maracatu", "Batería de maracatú", "Maracatu kit"],
        MARACATU,
    ),
    v(
        "drums.bossa",
        Drums,
        Synthesized,
        [
            "Bateria de bossa nova",
            "Batería de bossa nova",
            "Bossa nova kit",
        ],
        BOSSA,
    ),
    v(
        "piano.bright",
        Keys,
        Synthesized,
        ["Piano brilhante", "Piano brillante", "Bright piano"],
        CHORD,
    ),
    v(
        "piano.soft",
        Keys,
        Synthesized,
        ["Piano suave", "Piano suave", "Soft piano"],
        CHORD,
    ),
    v(
        "piano.honky_tonk",
        Keys,
        Synthesized,
        [
            "Piano de bar desafinado",
            "Piano de taberna desafinado",
            "Honky-tonk piano",
        ],
        CHORD,
    ),
    v(
        "piano.lofi",
        Keys,
        Synthesized,
        ["Piano lo-fi", "Piano lo-fi", "Lo-fi piano"],
        CHORD,
    ),
    v(
        "piano.toy",
        Keys,
        Synthesized,
        ["Piano de brinquedo", "Piano de juguete", "Toy piano"],
        HIGH,
    ),
    v(
        "keys.rhodes",
        Keys,
        Synthesized,
        ["Piano Rhodes", "Piano Rhodes", "Rhodes piano"],
        CHORD,
    ),
    v(
        "keys.suitcase",
        Keys,
        Synthesized,
        [
            "Piano suitcase com autopan",
            "Piano suitcase con autopan",
            "Suitcase piano",
        ],
        CHORD,
    ),
    v(
        "keys.dx",
        Keys,
        Synthesized,
        ["Piano DX de FM", "Piano DX de FM", "DX FM piano"],
        CHORD,
    ),
    v(
        "keys.stage",
        Keys,
        Synthesized,
        [
            "Piano elétrico de palco",
            "Piano eléctrico de escenario",
            "Stage electric piano",
        ],
        CHORD,
    ),
    v(
        "keys.wurly_tremolo",
        Keys,
        Synthesized,
        [
            "Wurly com tremolo",
            "Wurly con trémolo",
            "Wurly with tremolo",
        ],
        CHORD,
    ),
    v(
        "keys.clav_phaser",
        Keys,
        Synthesized,
        [
            "Clavinete com phaser",
            "Clavinet con phaser",
            "Phased clavinet",
        ],
        STAB,
    ),
    v(
        "organ.gospel",
        Keys,
        Synthesized,
        ["Órgão gospel", "Órgano gospel", "Gospel organ"],
        PAD,
    ),
    v(
        "organ.full",
        Keys,
        Synthesized,
        ["Órgão cheio", "Órgano lleno", "Full organ"],
        PAD,
    ),
    v(
        "organ.ballad",
        Keys,
        Synthesized,
        ["Órgão de balada", "Órgano de balada", "Ballad organ"],
        PAD,
    ),
    v(
        "organ.rock",
        Keys,
        Synthesized,
        [
            "Órgão de rock rasgado",
            "Órgano de rock rasgado",
            "Rock organ",
        ],
        PAD,
    ),
    v(
        "organ.principal",
        Keys,
        Synthesized,
        [
            "Órgão principal de igreja",
            "Órgano principal de iglesia",
            "Church principal organ",
        ],
        PAD,
    ),
    v(
        "keys.virginal",
        Keys,
        Synthesized,
        [
            "Cravo sintetizado",
            "Clave sintetizado",
            "Synth harpsichord",
        ],
        RUN,
    ),
    v(
        "keys.accordion",
        Keys,
        Synthesized,
        ["Acordeão", "Acordeón", "Accordion"],
        CHORD,
    ),
    v(
        "keys.musette",
        Keys,
        Synthesized,
        ["Acordeão musette", "Acordeón musette", "Musette accordion"],
        CHORD,
    ),
    v(
        "keys.harmonium",
        Keys,
        Synthesized,
        ["Harmônio", "Armonio", "Harmonium"],
        PAD,
    ),
    v(
        "mallets.soft_marimba",
        Mallets,
        Synthesized,
        [
            "Marimba de baquetas macias",
            "Marimba de baquetas blandas",
            "Soft-mallet marimba",
        ],
        RUN,
    ),
    v(
        "mallets.hard_xylophone",
        Mallets,
        Synthesized,
        [
            "Xilofone de baquetas duras",
            "Xilófono de baquetas duras",
            "Hard-mallet xylophone",
        ],
        HIGH,
    ),
    v(
        "mallets.motor_vibes",
        Mallets,
        Synthesized,
        [
            "Vibrafone com motor",
            "Vibráfono con motor",
            "Vibraphone with motor",
        ],
        RUN,
    ),
    v(
        "mallets.dry_vibes",
        Mallets,
        Synthesized,
        ["Vibrafone seco", "Vibráfono seco", "Dry vibraphone"],
        RUN,
    ),
    v(
        "mallets.music_box",
        Mallets,
        Synthesized,
        ["Caixinha de música", "Caja de música", "Music box"],
        HIGH,
    ),
    v(
        "mallets.mbira",
        Mallets,
        Synthesized,
        ["Mbira", "Mbira", "Mbira"],
        RUN,
    ),
    v(
        "mallets.balafon",
        Mallets,
        Synthesized,
        ["Balafom", "Balafón", "Balafon"],
        RUN,
    ),
    v(
        "mallets.gamelan",
        Mallets,
        Synthesized,
        [
            "Metalofone de gamelão",
            "Metalófono de gamelán",
            "Gamelan metallophone",
        ],
        RUN,
    ),
    v(
        "mallets.crystal",
        Mallets,
        Synthesized,
        [
            "Celesta de cristal",
            "Celesta de cristal",
            "Crystal celesta",
        ],
        HIGH,
    ),
    v(
        "bells.church",
        Mallets,
        Synthesized,
        ["Sino de igreja", "Campana de iglesia", "Church bell"],
        LONG,
    ),
    v(
        "bells.hand",
        Mallets,
        Synthesized,
        ["Sinos de mão", "Campanillas de mano", "Handbells"],
        RUN,
    ),
    v(
        "bells.glass",
        Mallets,
        Synthesized,
        ["Sino de vidro FM", "Campana de vidrio FM", "FM glass bell"],
        RUN,
    ),
    v(
        "bells.gong",
        Mallets,
        Synthesized,
        ["Gongo FM", "Gong FM", "FM gong"],
        GONG,
    ),
    v(
        "bells.crotales",
        Mallets,
        Synthesized,
        ["Crótalos", "Crótalos", "Crotales"],
        HIGH,
    ),
    v(
        "bells.chimes",
        Mallets,
        Synthesized,
        ["Sinos de vento", "Carillón de viento", "Wind chimes"],
        HIGH,
    ),
    v(
        "guitar.muted",
        Plucked,
        Synthesized,
        ["Violão abafado", "Guitarra apagada", "Palm-muted guitar"],
        CHORD,
    ),
    v(
        "guitar.jazz",
        Plucked,
        Synthesized,
        ["Guitarra de jazz", "Guitarra de jazz", "Jazz guitar"],
        CHORD,
    ),
    v(
        "guitar.twelve",
        Plucked,
        Synthesized,
        [
            "Violão de doze cordas",
            "Guitarra de doce cuerdas",
            "Twelve-string guitar",
        ],
        CHORD,
    ),
    v(
        "guitar.flamenco",
        Plucked,
        Synthesized,
        ["Violão flamenco", "Guitarra flamenca", "Flamenco guitar"],
        CHORD,
    ),
    v(
        "guitar.country",
        Plucked,
        Synthesized,
        ["Violão country", "Guitarra country", "Country guitar"],
        CHORD,
    ),
    v(
        "guitar.clean",
        Plucked,
        Synthesized,
        [
            "Guitarra limpa com chorus",
            "Guitarra limpia con chorus",
            "Clean chorus guitar",
        ],
        CHORD,
    ),
    v(
        "guitar.crunch",
        Plucked,
        Synthesized,
        [
            "Guitarra com crunch",
            "Guitarra con crunch",
            "Crunch guitar",
        ],
        CHORD,
    ),
    v(
        "guitar.lead",
        Plucked,
        Synthesized,
        [
            "Guitarra solo distorcida",
            "Guitarra solista distorsionada",
            "Distorted lead guitar",
        ],
        LEAD,
    ),
    v(
        "guitar.cavaquinho",
        Plucked,
        Synthesized,
        ["Cavaquinho", "Cavaquinho", "Cavaquinho"],
        RUN,
    ),
    v(
        "guitar.viola_caipira",
        Plucked,
        Synthesized,
        ["Viola caipira", "Viola caipira", "Viola caipira"],
        CHORD,
    ),
    v(
        "guitar.ukulele",
        Plucked,
        Synthesized,
        ["Ukulele", "Ukelele", "Ukulele"],
        CHORD,
    ),
    v(
        "guitar.banjo",
        Plucked,
        Synthesized,
        ["Banjo", "Banjo", "Banjo"],
        RUN,
    ),
    v(
        "guitar.mandolin",
        Plucked,
        Synthesized,
        ["Bandolim", "Mandolina", "Mandolin"],
        RUN,
    ),
    v(
        "world.oud",
        Plucked,
        Synthesized,
        ["Alaúde árabe (oud)", "Laúd árabe (oud)", "Oud"],
        RUN,
    ),
    v(
        "world.koto",
        Plucked,
        Synthesized,
        ["Koto", "Koto", "Koto"],
        RUN,
    ),
    v(
        "world.shamisen",
        Plucked,
        Synthesized,
        ["Shamisen", "Shamisen", "Shamisen"],
        RUN,
    ),
    v(
        "world.sitar",
        Plucked,
        Synthesized,
        ["Sitar", "Sitar", "Sitar"],
        RUN,
    ),
    v(
        "strings.violin_tasto",
        Strings,
        Synthesized,
        ["Violino sul tasto", "Violín sul tasto", "Violin sul tasto"],
        LONG,
    ),
    v(
        "strings.violin_ponticello",
        Strings,
        Synthesized,
        [
            "Violino sul ponticello",
            "Violín sul ponticello",
            "Violin sul ponticello",
        ],
        LONG,
    ),
    v(
        "strings.violin_legato",
        Strings,
        Synthesized,
        [
            "Violino legato expressivo",
            "Violín legato expresivo",
            "Expressive legato violin",
        ],
        LEAD,
    ),
    v(
        "strings.violin_spiccato",
        Strings,
        Synthesized,
        ["Violino spiccato", "Violín spiccato", "Spiccato violin"],
        RUN,
    ),
    v(
        "strings.rabeca",
        Strings,
        Synthesized,
        ["Rabeca", "Rabel (rabeca)", "Rabeca fiddle"],
        LEAD,
    ),
    v(
        "strings.viola_warm",
        Strings,
        Synthesized,
        ["Viola quente", "Viola cálida", "Warm viola"],
        LONG,
    ),
    v(
        "strings.cello_warm",
        Strings,
        Synthesized,
        ["Violoncelo quente", "Violonchelo cálido", "Warm cello"],
        LONG,
    ),
    v(
        "strings.cello_spiccato",
        Strings,
        Synthesized,
        [
            "Violoncelo spiccato",
            "Violonchelo spiccato",
            "Spiccato cello",
        ],
        LOW,
    ),
    v(
        "strings.bass_slow",
        Strings,
        Synthesized,
        ["Contrabaixo lento", "Contrabajo lento", "Slow double bass"],
        LOW,
    ),
    v(
        "strings.section_swell",
        Strings,
        Synthesized,
        [
            "Cordas em crescendo",
            "Cuerdas en crescendo",
            "String swell",
        ],
        PAD,
    ),
    v(
        "strings.section_tremolo",
        Strings,
        Synthesized,
        ["Cordas em trêmolo", "Cuerdas en trémolo", "String tremolo"],
        PAD,
    ),
    v(
        "strings.section_staccato",
        Strings,
        Synthesized,
        [
            "Cordas em staccato",
            "Cuerdas en staccato",
            "String staccato",
        ],
        STAB,
    ),
    v(
        "strings.section_wide",
        Strings,
        Synthesized,
        ["Cordas amplas", "Cuerdas amplias", "Wide string section"],
        PAD,
    ),
    v(
        "bass.pick",
        Bass,
        Synthesized,
        ["Baixo de palheta", "Bajo con púa", "Picked bass"],
        LOW,
    ),
    v(
        "bass.fretless",
        Bass,
        Synthesized,
        ["Baixo fretless", "Bajo fretless", "Fretless bass"],
        LOW,
    ),
    v(
        "bass.muted",
        Bass,
        Synthesized,
        ["Baixo abafado", "Bajo apagado", "Muted bass"],
        LOW,
    ),
    v(
        "bass.slap_bright",
        Bass,
        Synthesized,
        [
            "Baixo slap brilhante",
            "Bajo slap brillante",
            "Bright slap bass",
        ],
        SLAP,
    ),
    v(
        "bass.dub",
        Bass,
        Synthesized,
        ["Baixo dub", "Bajo dub", "Dub bass"],
        LOW,
    ),
    v(
        "bass.808_boom",
        Bass,
        Synthesized,
        [
            "Baixo 808 estrondoso",
            "Bajo 808 atronador",
            "Booming 808 bass",
        ],
        LOW,
    ),
    v(
        "bass.808_dirty",
        Bass,
        Synthesized,
        ["Baixo 808 sujo", "Bajo 808 sucio", "Dirty 808 bass"],
        LOW,
    ),
    v(
        "bass.sub",
        Bass,
        Synthesized,
        ["Subgrave senoidal", "Subgrave senoidal", "Sine sub bass"],
        LOW,
    ),
    v(
        "bass.squelch",
        Bass,
        Synthesized,
        [
            "Baixo acid esguichado",
            "Bajo acid chillón",
            "Squelchy acid bass",
        ],
        ACID,
    ),
    v(
        "bass.acid_square",
        Bass,
        Synthesized,
        [
            "Baixo acid de onda quadrada",
            "Bajo acid de onda cuadrada",
            "Square acid bass",
        ],
        ACID,
    ),
    v(
        "bass.acid_wet",
        Bass,
        Synthesized,
        [
            "Baixo acid ressonante",
            "Bajo acid resonante",
            "Resonant acid bass",
        ],
        ACID,
    ),
    v(
        "bass.pulse",
        Bass,
        Synthesized,
        ["Baixo de pulso", "Bajo de pulso", "Pulse bass"],
        LOW,
    ),
    v(
        "bass.growl",
        Bass,
        Synthesized,
        ["Baixo rosnado", "Bajo gruñón", "Growl bass"],
        LOW,
    ),
    v(
        "bass.house",
        Bass,
        Synthesized,
        ["Baixo de house", "Bajo de house", "House bass"],
        LOW,
    ),
    v(
        "bass.fm",
        Bass,
        Synthesized,
        ["Baixo FM", "Bajo FM", "FM bass"],
        LOW,
    ),
    v(
        "bass.fm_hard",
        Bass,
        Synthesized,
        ["Baixo FM duro", "Bajo FM duro", "Hard FM bass"],
        LOW,
    ),
    v(
        "flute.breathy",
        Winds,
        Synthesized,
        ["Flauta soprada", "Flauta soplada", "Breathy flute"],
        LEAD,
    ),
    v(
        "flute.pan",
        Winds,
        Synthesized,
        ["Flauta de pã", "Flauta de pan", "Pan flute"],
        LEAD,
    ),
    v(
        "flute.pife",
        Winds,
        Synthesized,
        ["Pífano", "Pífano", "Pífano fife"],
        LEAD,
    ),
    v(
        "flute.shakuhachi",
        Winds,
        Synthesized,
        ["Shakuhachi", "Shakuhachi", "Shakuhachi"],
        LEAD,
    ),
    v(
        "flute.bansuri",
        Winds,
        Synthesized,
        ["Bansuri", "Bansuri", "Bansuri"],
        LEAD,
    ),
    v(
        "flute.piccolo",
        Winds,
        Synthesized,
        ["Flautim", "Flautín", "Piccolo"],
        HIGH,
    ),
    v(
        "flute.ocarina",
        Winds,
        Synthesized,
        ["Ocarina", "Ocarina", "Ocarina"],
        LEAD,
    ),
    v(
        "clarinet.chalumeau",
        Winds,
        Synthesized,
        [
            "Clarinete grave (chalumeau)",
            "Clarinete grave (chalumeau)",
            "Chalumeau clarinet",
        ],
        LEAD,
    ),
    v(
        "clarinet.klezmer",
        Winds,
        Synthesized,
        ["Clarinete klezmer", "Clarinete klezmer", "Klezmer clarinet"],
        LEAD,
    ),
    v(
        "sax.smooth",
        Winds,
        Synthesized,
        ["Sax suave", "Saxo suave", "Smooth sax"],
        LEAD,
    ),
    v(
        "sax.growl",
        Winds,
        Synthesized,
        ["Sax rasgado", "Saxo rasgado", "Growling sax"],
        LEAD,
    ),
    v(
        "sax.breathy",
        Winds,
        Synthesized,
        ["Sax soprado", "Saxo soplado", "Breathy sax"],
        LEAD,
    ),
    v(
        "trumpet.muted",
        Winds,
        Synthesized,
        [
            "Trompete com surdina",
            "Trompeta con sordina",
            "Muted trumpet",
        ],
        LEAD,
    ),
    v(
        "trumpet.flugel",
        Winds,
        Synthesized,
        ["Fliscorne", "Fliscorno", "Flugelhorn"],
        LEAD,
    ),
    v(
        "trumpet.mariachi",
        Winds,
        Synthesized,
        [
            "Trompete de mariachi",
            "Trompeta de mariachi",
            "Mariachi trumpet",
        ],
        LEAD,
    ),
    v(
        "trombone.soft",
        Winds,
        Synthesized,
        ["Trombone suave", "Trombón suave", "Soft trombone"],
        LONG,
    ),
    v(
        "trombone.growl",
        Winds,
        Synthesized,
        ["Trombone rasgado", "Trombón rasgado", "Growling trombone"],
        LONG,
    ),
    v(
        "choir.eh",
        Voices,
        Synthesized,
        ["Coro em é", "Coro en e", "Choir on eh"],
        PAD,
    ),
    v(
        "choir.ee",
        Voices,
        Synthesized,
        ["Coro em i", "Coro en i", "Choir on ee"],
        PAD,
    ),
    v(
        "choir.oh",
        Voices,
        Synthesized,
        ["Coro em ó", "Coro en o", "Choir on oh"],
        PAD,
    ),
    v(
        "choir.uu",
        Voices,
        Synthesized,
        ["Coro em u", "Coro en u", "Choir on oo"],
        PAD,
    ),
    v(
        "choir.soft",
        Voices,
        Synthesized,
        ["Coro suave", "Coro suave", "Soft choir"],
        PAD,
    ),
    v(
        "choir.whisper",
        Voices,
        Synthesized,
        ["Coro sussurrado", "Coro susurrado", "Whispering choir"],
        PAD,
    ),
    v(
        "choir.swell",
        Voices,
        Synthesized,
        ["Coro em crescendo", "Coro en crescendo", "Choir swell"],
        PAD,
    ),
    v(
        "voice.hum",
        Voices,
        Synthesized,
        ["Voz cantarolada", "Voz tarareada", "Hummed voice"],
        LONG,
    ),
    v(
        "voice.opera",
        Voices,
        Synthesized,
        ["Voz lírica", "Voz lírica", "Operatic voice"],
        LONG,
    ),
    v(
        "voice.chop",
        Voices,
        Synthesized,
        ["Voz picotada", "Voz cortada", "Vocal chop"],
        RUN,
    ),
    v(
        "voice.robot",
        Voices,
        Synthesized,
        ["Voz de robô", "Voz de robot", "Robot voice"],
        LONG,
    ),
    v(
        "lead.fat_saw",
        Synth,
        Synthesized,
        [
            "Lead de serra gorda",
            "Lead de sierra gruesa",
            "Fat saw lead",
        ],
        LEAD,
    ),
    v(
        "lead.soft",
        Synth,
        Synthesized,
        ["Lead suave", "Lead suave", "Soft lead"],
        LEAD,
    ),
    v(
        "lead.theremin",
        Synth,
        Synthesized,
        ["Teremim", "Theremín", "Theremin"],
        LEAD,
    ),
    v(
        "lead.80s",
        Synth,
        Synthesized,
        ["Lead dos anos 80", "Lead de los 80", "80s lead"],
        LEAD,
    ),
    v(
        "lead.glide",
        Synth,
        Synthesized,
        [
            "Lead monofônico deslizante",
            "Lead monofónico deslizante",
            "Gliding mono lead",
        ],
        LEAD,
    ),
    v(
        "lead.bit",
        Synth,
        Synthesized,
        ["Lead de 8 bits", "Lead de 8 bits", "8-bit lead"],
        LEAD,
    ),
    v(
        "lead.scream",
        Synth,
        Synthesized,
        ["Lead gritado", "Lead gritado", "Screaming lead"],
        LEAD,
    ),
    v(
        "lead.pwm",
        Synth,
        Synthesized,
        ["Lead PWM", "Lead PWM", "PWM lead"],
        LEAD,
    ),
    v(
        "lead.pluck_lead",
        Synth,
        Synthesized,
        ["Lead curto", "Lead corto", "Plucked lead"],
        LEAD,
    ),
    v(
        "lead.flute_synth",
        Synth,
        Synthesized,
        ["Flauta sintética", "Flauta sintética", "Synth flute"],
        LEAD,
    ),
    v(
        "pad.warm_slow",
        Synth,
        Synthesized,
        ["Pad quente e lento", "Pad cálido y lento", "Slow warm pad"],
        PAD,
    ),
    v(
        "pad.glass_slow",
        Synth,
        Synthesized,
        [
            "Pad de vidro lento",
            "Pad de vidrio lento",
            "Slow glass pad",
        ],
        PAD,
    ),
    v(
        "pad.dark_sine",
        Synth,
        Synthesized,
        [
            "Pad escuro senoidal",
            "Pad oscuro senoidal",
            "Dark sine pad",
        ],
        PAD,
    ),
    v(
        "pad.analog_wide",
        Synth,
        Synthesized,
        [
            "Pad analógico amplo",
            "Pad analógico amplio",
            "Wide analog pad",
        ],
        PAD,
    ),
    v(
        "pad.ensemble",
        Synth,
        Synthesized,
        [
            "Pad de ensemble de cordas",
            "Pad de ensemble de cuerdas",
            "String ensemble pad",
        ],
        PAD,
    ),
    v(
        "pad.vocal",
        Synth,
        Synthesized,
        ["Pad vocal", "Pad vocal", "Vocal pad"],
        PAD,
    ),
    v(
        "pad.tape",
        Synth,
        Synthesized,
        ["Pad em fita", "Pad en cinta", "Tape pad"],
        PAD,
    ),
    v(
        "pad.space",
        Synth,
        Synthesized,
        ["Pad espacial", "Pad espacial", "Space pad"],
        PAD,
    ),
    v(
        "pad.choir_dream",
        Synth,
        Synthesized,
        [
            "Pad de coro sonhado",
            "Pad de coro soñado",
            "Dream choir pad",
        ],
        PAD,
    ),
    v(
        "pad.sweep_slow",
        Synth,
        Synthesized,
        [
            "Pad de varredura lenta",
            "Pad de barrido lento",
            "Slow sweep pad",
        ],
        PAD,
    ),
    v(
        "pad.pulse_soft",
        Synth,
        Synthesized,
        ["Pad de pulso suave", "Pad de pulso suave", "Soft pulse pad"],
        PAD,
    ),
    v(
        "pluck.soft",
        Synth,
        Synthesized,
        ["Pluck suave", "Pluck suave", "Soft pluck"],
        RUN,
    ),
    v(
        "pluck.edm",
        Synth,
        Synthesized,
        ["Pluck de EDM", "Pluck de EDM", "EDM pluck"],
        RUN,
    ),
    v(
        "pluck.harp",
        Synth,
        Synthesized,
        ["Harpa sintética", "Arpa sintética", "Synth harp"],
        RUN,
    ),
    v(
        "pluck.dream",
        Synth,
        Synthesized,
        [
            "Pluck de sino sonhado",
            "Pluck de campana soñada",
            "Dream bell pluck",
        ],
        RUN,
    ),
    v(
        "pluck.crystal",
        Synth,
        Synthesized,
        [
            "Pluck de cristal longo",
            "Pluck de cristal largo",
            "Long crystal pluck",
        ],
        RUN,
    ),
    v(
        "pluck.chip",
        Synth,
        Synthesized,
        ["Pluck de 8 bits", "Pluck de 8 bits", "Chip pluck"],
        RUN,
    ),
    v(
        "brass.fat",
        Synth,
        Synthesized,
        [
            "Metais sintéticos gordos",
            "Metales sintéticos gruesos",
            "Fat synth brass",
        ],
        STAB,
    ),
    v(
        "brass.wide",
        Synth,
        Synthesized,
        [
            "Metais suaves amplos",
            "Metales suaves amplios",
            "Wide soft horns",
        ],
        STAB,
    ),
    v(
        "brass.house_stab",
        Synth,
        Synthesized,
        ["Stab de house", "Stab de house", "House stab"],
        STAB,
    ),
    v(
        "brass.mellow",
        Synth,
        Synthesized,
        ["Metais macios", "Metales suaves", "Mellow brass"],
        STAB,
    ),
    v(
        "fx.storm",
        Synth,
        Synthesized,
        ["Tempestade", "Tormenta", "Storm"],
        HIT,
    ),
    v(
        "fx.riser_short",
        Synth,
        Synthesized,
        ["Subida curta", "Subida corta", "Short riser"],
        HIT,
    ),
    v(
        "fx.zap_echo",
        Synth,
        Synthesized,
        [
            "Laser com ressonância",
            "Láser con resonancia",
            "Resonant zap",
        ],
        HIT,
    ),
    v(
        "fx.sub_drop",
        Synth,
        Synthesized,
        ["Queda de subgrave", "Caída de subgrave", "Sub drop"],
        HIT,
    ),
    v(
        "fx.static",
        Synth,
        Synthesized,
        ["Estática", "Estática", "Static"],
        HIT,
    ),
];

/// A group of voices inside a family, for the Sounds panel and the book:
/// the piano and the organ are both keyboards, and a person looking for an
/// organ should not have to read past every piano.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    /// `family.group`, such as `keys.organs`.
    pub code: &'static str,
    pub family: Family,
    names: [&'static str; 3],
    /// The codes of its voices, in the order they are listed.
    pub voices: &'static [&'static str],
}

impl Group {
    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Pt => self.names[0],
            Lang::Es => self.names[1],
            Lang::En => self.names[2],
        }
    }
}

const fn g(
    code: &'static str,
    family: Family,
    names: [&'static str; 3],
    voices: &'static [&'static str],
) -> Group {
    Group {
        code,
        family,
        names,
        voices,
    }
}

/// Every voice is in one group, and every group is in the family its voices
/// are: a test holds the table to that. Families and groups are listed in
/// the order the panel shows them.
pub const GROUPS: &[Group] = &[
    g(
        "drums.electronic",
        Drums,
        ["Eletrônicas", "Electrónicas", "Electronic kits"],
        &[
            "drums.kit",
            "drums.808",
            "drums.909",
            "drums.606",
            "drums.cr78",
            "drums.trap",
            "drums.techno",
            "drums.house",
            "drums.dnb",
            "drums.lofi",
            "drums.808_boom",
            "drums.909_punch",
            "drums.trap_dark",
            "drums.lofi_tape",
            "drums.industrial",
            "drums.synthwave",
        ],
    ),
    g(
        "drums.acoustic",
        Drums,
        ["Acústicas", "Acústicas", "Acoustic kits"],
        &[
            "drums.acoustic",
            "drums.alesson",
            "drums.modeled",
            "drums.jazz",
            "drums.rock",
            "drums.funk",
            "drums.brushes",
        ],
    ),
    g(
        "drums.brazilian",
        Drums,
        [
            "Percussão brasileira",
            "Percusión brasileña",
            "Brazilian percussion",
        ],
        &[
            "drums.samba",
            "drums.baiao",
            "drums.maracatu",
            "drums.bossa",
        ],
    ),
    g(
        "keys.pianos",
        Keys,
        ["Pianos", "Pianos", "Pianos"],
        &[
            "piano.grand",
            "piano.upright",
            "poly.polysynth_piano",
            "piano.bright",
            "piano.soft",
            "piano.honky_tonk",
            "piano.lofi",
            "piano.toy",
        ],
    ),
    g(
        "keys.electric",
        Keys,
        [
            "Elétricos e sintetizados",
            "Eléctricos y sintetizados",
            "Electric and synth keys",
        ],
        &[
            "keys.epiano",
            "poly.fm_electric_piano",
            "poly.wurly",
            "poly.clavinet",
            "poly.juno_keys",
            "poly.vibraphone",
            "keys.rhodes",
            "keys.suitcase",
            "keys.dx",
            "keys.stage",
            "keys.wurly_tremolo",
            "keys.clav_phaser",
        ],
    ),
    g(
        "keys.organs",
        Keys,
        ["Órgãos", "Órganos", "Organs"],
        &[
            "keys.organ",
            "organ.pipe",
            "poly.drawbar_organ",
            "organ.gospel",
            "organ.full",
            "organ.ballad",
            "organ.rock",
            "organ.principal",
        ],
    ),
    g(
        "keys.reeds",
        Keys,
        [
            "Cravos e palhetas",
            "Clavecines y lengüetas",
            "Harpsichords and reeds",
        ],
        &[
            "keys.harpsichord",
            "keys.virginal",
            "keys.accordion",
            "keys.musette",
            "keys.harmonium",
        ],
    ),
    g(
        "mallets.mallets",
        Mallets,
        ["Lâminas", "Láminas", "Mallets"],
        &[
            "mallets.marimba",
            "mallets.vibraphone",
            "mallets.xylophone",
            "mallets.glockenspiel",
            "mallets.kalimba",
            "mallets.celesta",
            "mallets.steelpan",
            "mallets.soft_marimba",
            "mallets.hard_xylophone",
            "mallets.motor_vibes",
            "mallets.dry_vibes",
            "mallets.music_box",
            "mallets.mbira",
            "mallets.balafon",
            "mallets.gamelan",
            "mallets.crystal",
        ],
    ),
    g(
        "mallets.bells",
        Mallets,
        ["Sinos", "Campanas", "Bells"],
        &[
            "bells.tubular",
            "keys.bell",
            "bells.church",
            "bells.hand",
            "bells.glass",
            "bells.gong",
            "bells.crotales",
            "bells.chimes",
        ],
    ),
    g(
        "plucked.guitars",
        Plucked,
        ["Violões e guitarras", "Guitarras", "Guitars"],
        &[
            "guitar.nylon",
            "guitar.steel",
            "guitar.muted",
            "guitar.jazz",
            "guitar.twelve",
            "guitar.flamenco",
            "guitar.country",
            "guitar.clean",
            "guitar.crunch",
            "guitar.lead",
        ],
    ),
    g(
        "plucked.folk",
        Plucked,
        ["Cordas populares", "Cuerdas populares", "Folk strings"],
        &[
            "harp",
            "guitar.cavaquinho",
            "guitar.viola_caipira",
            "guitar.ukulele",
            "guitar.banjo",
            "guitar.mandolin",
        ],
    ),
    g(
        "plucked.world",
        Plucked,
        ["Cordas do mundo", "Cuerdas del mundo", "World strings"],
        &["world.oud", "world.koto", "world.shamisen", "world.sitar"],
    ),
    g(
        "strings.solo",
        Strings,
        ["Solistas", "Solistas", "Solo strings"],
        &[
            "strings.violin",
            "strings.viola",
            "strings.cello",
            "strings.bass",
            "strings.violin_tasto",
            "strings.violin_ponticello",
            "strings.violin_legato",
            "strings.violin_spiccato",
            "strings.rabeca",
            "strings.viola_warm",
            "strings.cello_warm",
            "strings.cello_spiccato",
            "strings.bass_slow",
        ],
    ),
    g(
        "strings.sections",
        Strings,
        ["Naipes", "Secciones", "Sections"],
        &[
            "strings.section",
            "strings.section_swell",
            "strings.section_tremolo",
            "strings.section_staccato",
            "strings.section_wide",
        ],
    ),
    g(
        "strings.pizzicato",
        Strings,
        ["Pizzicato", "Pizzicato", "Pizzicato"],
        &[
            "strings.violin_pizz",
            "strings.cello_pizz",
            "strings.bass_pizz",
        ],
    ),
    g(
        "bass.electric",
        Bass,
        ["Baixos elétricos", "Bajos eléctricos", "Electric basses"],
        &[
            "bass.finger",
            "bass.slap",
            "bass.pick",
            "bass.fretless",
            "bass.muted",
            "bass.slap_bright",
        ],
    ),
    g(
        "bass.sub",
        Bass,
        ["808 e subgraves", "808 y subgraves", "808 and sub"],
        &[
            "bass.808",
            "poly.deep_sub",
            "poly.808_glide",
            "bass.dub",
            "bass.808_boom",
            "bass.808_dirty",
            "bass.sub",
        ],
    ),
    g(
        "bass.acid",
        Bass,
        ["Acid", "Acid", "Acid"],
        &[
            "bass.acid",
            "poly.acid_line",
            "bass.squelch",
            "bass.acid_square",
            "bass.acid_wet",
        ],
    ),
    g(
        "bass.synth",
        Bass,
        ["Baixos sintetizados", "Bajos sintetizados", "Synth basses"],
        &[
            "bass.synth",
            "poly.moog_bass",
            "poly.reese",
            "poly.wobble_bass",
            "poly.fm_growl",
            "poly.house_organ_bass",
            "poly.garage_square",
            "poly.wavetable_growl",
            "poly.synthpop_bass",
            "poly.funk_bass",
            "poly.rolling_bass",
            "poly.rubber_bass",
            "poly.talking_bass",
            "bass.pulse",
            "bass.growl",
            "bass.house",
            "bass.fm",
            "bass.fm_hard",
        ],
    ),
    g(
        "winds.flutes",
        Winds,
        ["Flautas", "Flautas", "Flutes"],
        &[
            "flute",
            "recorder.alto",
            "flute.breathy",
            "flute.pan",
            "flute.pife",
            "flute.shakuhachi",
            "flute.bansuri",
            "flute.piccolo",
            "flute.ocarina",
        ],
    ),
    g(
        "winds.reeds",
        Winds,
        ["Palhetas", "Cañas", "Reeds"],
        &[
            "clarinet",
            "sax",
            "sax.tenor",
            "harmonica",
            "clarinet.chalumeau",
            "clarinet.klezmer",
            "sax.smooth",
            "sax.growl",
            "sax.breathy",
        ],
    ),
    g(
        "winds.brass",
        Winds,
        ["Metais", "Metales", "Brass"],
        &[
            "trumpet",
            "trombone",
            "trumpet.muted",
            "trumpet.flugel",
            "trumpet.mariachi",
            "trombone.soft",
            "trombone.growl",
        ],
    ),
    g(
        "voices.choirs",
        Voices,
        ["Coros", "Coros", "Choirs"],
        &[
            "choir.aah",
            "choir.ooh",
            "choir.eh",
            "choir.ee",
            "choir.oh",
            "choir.uu",
            "choir.soft",
            "choir.whisper",
            "choir.swell",
        ],
    ),
    g(
        "voices.solo",
        Voices,
        ["Solistas", "Solistas", "Solo voices"],
        &[
            "voice.solo",
            "voice.hum",
            "voice.opera",
            "voice.chop",
            "voice.robot",
        ],
    ),
    g(
        "synth.basic",
        Synth,
        ["Ondas básicas", "Ondas básicas", "Basic waves"],
        &["synth.saw", "synth.square", "synth.triangle", "synth.sine"],
    ),
    g(
        "synth.leads",
        Synth,
        ["Leads", "Leads", "Leads"],
        &[
            "synth.lead",
            "synth.supersaw",
            "poly.trance_supersaw",
            "poly.square_lead",
            "poly.sync_lead",
            "poly.chiptune",
            "poly.hoover",
            "poly.mono_saw_lead",
            "poly.whistle_lead",
            "poly.digital_lead",
            "poly.talking_lead",
            "poly.screamer",
            "poly.future_lead",
            "lead.fat_saw",
            "lead.soft",
            "lead.theremin",
            "lead.80s",
            "lead.glide",
            "lead.bit",
            "lead.scream",
            "lead.pwm",
            "lead.pluck_lead",
            "lead.flute_synth",
        ],
    ),
    g(
        "synth.pads",
        Synth,
        ["Pads", "Pads", "Pads"],
        &[
            "synth.pad",
            "synth.strings",
            "poly.warm_analog_pad",
            "poly.string_machine",
            "poly.glass_pad",
            "poly.dark_drone",
            "poly.choir_pad",
            "poly.formant_pad",
            "poly.pwm_pad",
            "poly.shimmer_pad",
            "poly.evolving_spectra",
            "poly.soft_sine_pad",
            "poly.comb_wash",
            "poly.sweep_pad",
            "pad.warm_slow",
            "pad.glass_slow",
            "pad.dark_sine",
            "pad.analog_wide",
            "pad.ensemble",
            "pad.vocal",
            "pad.tape",
            "pad.space",
            "pad.choir_dream",
            "pad.sweep_slow",
            "pad.pulse_soft",
        ],
    ),
    g(
        "synth.plucks",
        Synth,
        ["Plucks", "Plucks", "Plucks"],
        &[
            "synth.pluck",
            "poly.house_pluck",
            "poly.bell_pluck",
            "poly.marimba",
            "poly.plucked_string",
            "poly.future_pluck",
            "poly.glass_pluck",
            "poly.trance_pluck",
            "poly.pizzicato",
            "poly.kalimba",
            "pluck.soft",
            "pluck.edm",
            "pluck.harp",
            "pluck.dream",
            "pluck.crystal",
            "pluck.chip",
        ],
    ),
    g(
        "synth.brass",
        Synth,
        ["Metais e stabs", "Metales y stabs", "Brass and stabs"],
        &[
            "synth.brass",
            "poly.synth_brass",
            "poly.brass_stab",
            "poly.jump_brass",
            "poly.rave_chord_stab",
            "poly.soft_horns",
            "poly.fanfare",
            "brass.fat",
            "brass.wide",
            "brass.house_stab",
            "brass.mellow",
        ],
    ),
    g(
        "synth.fx",
        Synth,
        ["Efeitos", "Efectos", "Effects"],
        &[
            "poly.riser",
            "poly.downlifter",
            "poly.noise_sweep",
            "poly.laser_zap",
            "poly.random_bleeps",
            "poly.wind",
            "poly.impact_boom",
            "poly.siren",
            "fx.storm",
            "fx.riser_short",
            "fx.zap_echo",
            "fx.sub_drop",
            "fx.static",
        ],
    ),
];

/// The group a voice is listed in.
pub fn group_of(code: &str) -> Option<&'static Group> {
    GROUPS.iter().find(|g| g.voices.contains(&code))
}

/// The voices of a group, as the catalogue has them.
pub fn voices_of(group: &Group) -> impl Iterator<Item = &'static Voice> + '_ {
    group
        .voices
        .iter()
        .filter_map(|c| VOICES.iter().find(|v| v.code == *c))
}

/// Short names kept from before the catalogue, and what they play.
pub const ALIASES: &[(&str, &str)] = &[
    ("synth.sawtooth", "synth.saw"),
    ("pluck", "synth.pluck"),
    ("keys", "keys.epiano"),
    ("piano", "piano.grand"),
    ("organ", "keys.organ"),
    ("guitar", "guitar.nylon"),
    ("drums", "drums.kit"),
];

/// The effects a chain may name: Manguebyte's, in the order it runs them.
/// `tube` is Manguebyte's drive set up as a valve: its smooth curve, a
/// moderate gain and the level brought back down. The formant filter, the
/// tape, the ring modulator, the frequency shifter, the transient shaper,
/// the multiband compressor, the widener and the granular delay came with
/// Manguebyte's engine of revision 1.
pub const EFFECTS: &[&str] = &[
    "highpass",
    "lowpass",
    "formant",
    "eq",
    "drive",
    "tube",
    "tape",
    "bitcrush",
    "ringmod",
    "freqshift",
    "transient",
    "compressor",
    "multiband",
    "chorus",
    "flanger",
    "phaser",
    "tremolo",
    "autopan",
    "widener",
    "delay",
    "granular",
    "reverb",
];

/// The effect a word names, in English: `valvula` and `válvula` are `tube`.
pub fn effect(name: &str) -> Option<&'static str> {
    EFFECTS.iter().copied().find(|e| crate::words::is(name, e))
}

/// A parameter's id with its effect in English: `valvula.drive` is
/// `tube.drive`.
pub fn param_id(id: String) -> String {
    match id.split_once('.') {
        Some((head, rest)) => match effect(head) {
            Some(e) if e != head => format!("{e}.{rest}"),
            _ => id,
        },
        None => id,
    }
}

/// The voice a code names, aliases included.
pub fn find(code: &str) -> Option<&'static Voice> {
    let code = ALIASES
        .iter()
        .find(|(a, _)| *a == code)
        .map_or(code, |(_, to)| to);
    VOICES.iter().find(|v| v.code == code)
}

/// The known code closest to `code`, for "did you mean".
pub fn closest(code: &str) -> Option<&'static str> {
    VOICES
        .iter()
        .map(|v| v.code)
        .chain(EFFECTS.iter().copied())
        .map(|c| (crate::suggest::distance(code, c), c))
        .filter(|(d, c)| *d <= 3.max(c.len() / 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_named_in_every_language() {
        for (i, v) in VOICES.iter().enumerate() {
            assert!(
                VOICES[i + 1..].iter().all(|w| w.code != v.code),
                "{}",
                v.code
            );
            for lang in [Lang::Pt, Lang::Es, Lang::En] {
                assert!(!v.name(lang).is_empty());
            }
        }
        for (alias, to) in ALIASES {
            assert!(find(alias).is_some_and(|v| v.code == *to), "{alias}");
        }
    }

    #[test]
    fn every_voice_is_in_one_group_of_its_family() {
        for v in VOICES {
            let groups: Vec<_> = GROUPS
                .iter()
                .filter(|g| g.voices.contains(&v.code))
                .collect();
            assert_eq!(groups.len(), 1, "{} is in {} groups", v.code, groups.len());
            assert_eq!(groups[0].family, v.family, "{}", v.code);
        }
        for g in GROUPS {
            assert!(!g.voices.is_empty(), "{}", g.code);
            assert_eq!(voices_of(g).count(), g.voices.len(), "{}", g.code);
            assert!(g.code.starts_with(g.family.code()), "{}", g.code);
            for lang in [Lang::Pt, Lang::Es, Lang::En] {
                assert!(!g.name(lang).is_empty());
            }
        }
        // Families come in the order of Family::ALL, each one with a group.
        let mut last = 0;
        for g in GROUPS {
            let at = Family::ALL.iter().position(|f| *f == g.family).unwrap();
            assert!(at >= last, "{} is out of order", g.code);
            last = at;
        }
        for f in Family::ALL {
            assert!(GROUPS.iter().any(|g| g.family == f), "{}", f.code());
        }
        let in_groups: usize = GROUPS.iter().map(|g| g.voices.len()).sum();
        assert_eq!(in_groups, VOICES.len());
    }

    /// The Sounds panel plays a voice's demo as a part of a piece; it must
    /// compile, and a drum kit's with no complaint about its lines.
    #[test]
    fn every_demo_compiles_as_the_panel_plays_it() {
        for v in VOICES {
            let (part, body) = if v.family == Family::Drums {
                (
                    "drums",
                    v.demo
                        .lines()
                        .map(|l| format!("  {l}"))
                        .collect::<Vec<_>>()
                        .join(
                            "
",
                        ),
                )
            } else {
                ("som", format!("  melodia = {}", v.demo))
            };
            let src = format!(
                "tempo: 100
{part}: {}
{part} {{
{body}
}}",
                v.code
            );
            let c = crate::compile(&src);
            assert!(c.diagnostics.is_empty(), "{}: {:?}", v.code, c.diagnostics);
        }
    }

    #[test]
    fn a_misspelt_voice_finds_its_closest_code() {
        assert_eq!(closest("bass.slapp"), Some("bass.slap"));
        assert_eq!(closest("piano.grande"), Some("piano.grand"));
        assert_eq!(closest("zzzzzzzzzzzz"), None);
    }

    #[test]
    fn every_voice_can_be_written_in_a_chain() {
        for v in VOICES {
            let src = format!("som: {} -> reverb\nsom {{\n  m = | c4 _ _ _ |\n}}", v.code);
            let c = crate::compile(&src);
            assert!(c.diagnostics.is_empty(), "{}: {:?}", v.code, c.diagnostics);
            assert_eq!(c.piece.parts[0].chain[0], v.code);
        }
        let c = crate::compile("som: bass.slapp\nsom {\n  m = | c2 _ _ _ |\n}");
        assert!(matches!(
            &c.diagnostics[0].message,
            crate::diag::Message::UnknownSound { closest: Some(x), .. } if x == "bass.slap"
        ));
    }
}
