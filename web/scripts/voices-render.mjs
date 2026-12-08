// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// Renders every voice Manguebyte plays by itself, with nothing to download
// (the synthesized and modelled ones of MB_VOICES in src/audio.ts), on the
// engine in public/manguebyte/, the way the editor sets it up: the
// instrument, its preset and knobs, the voice's own effects and the part's
// defaults. A pitched voice plays a low note, a chord and a high note; a
// drum kit plays its kick, snare and hat, and the Brazilian percussion on
// top. It fails when a voice is silent where it should sound, not a
// finite number, or clipped, and when a voice sounds only a hair from
// another (a name for the same sound). It prints a table of what it heard.
//
//   node scripts/voices-render.mjs [--audio=<audio.ts>] [--json=<out.json>] [--wav=<folder>]
//
// `--json` also writes each voice's level and a hash of what it rendered,
// which `--audio=` lets one compare between two versions of the editor's
// tables: the voices that were there stay bit for bit the same.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { QUANTUM, RATE, startEngine } from "./engine-host.mjs";

const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const flag = (name) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const audio = readFileSync(flag("audio") ?? join(web, "src", "audio.ts"), "utf8");
const table = (name) => {
  const found = audio.match(new RegExp(`^const ${name}\\b[^=]*= (\\{\\n[\\s\\S]*?\\n\\});$`, "m"));
  assert.ok(found, `src/audio.ts has no table ${name}`);
  return new Function(`return ${found[1]};`)();
};
const voices = table("MB_VOICES");
const percussion = table("PERC_KEYS");
const lift = Number(audio.match(/^const MB_LIFT = (-?[\d.]+);/m)?.[1]);
assert.ok(Number.isFinite(lift), "src/audio.ts has no MB_LIFT");

const KITS = new Set(["drums", "sampler_kit", "analog_kit", "drum_kit"]);
const PERCUSSION = ["pandeiro-thumb", "pandeiro-slap", "surdo-open", "zabumba-open", "tamborim-open", "triangle-open", "agogo-high"];
const FRAMES = QUANTUM;
const quanta = (seconds) => Math.ceil((seconds * RATE) / FRAMES);

const one = flag("one");
const { engine, render, close } = one
  ? await startEngine(join(web, "public", "manguebyte"))
  : { engine: null, render: null, close: async () => {} };

/** What a part plays: a list of segments, each the keys that start and for
 * how long they are held, then how long it rings. */
function plan(kind) {
  if (KITS.has(kind)) {
    const hit = (key) => ({ keys: [key], hold: 0.05, tail: 0.5 });
    return [hit(36), hit(38), hit(42), ...PERCUSSION.map((p) => hit(percussion[p]))];
  }
  return [
    { keys: [48], hold: 0.8, tail: 0.8 },
    { keys: [60, 64, 67], hold: 1, tail: 1 },
    { keys: [72], hold: 0.6, tail: 0.6 },
  ];
}

/** The part as the editor makes it: the voice, then the numbers of
 * configurePart's defaults (a part with no numbers written). */
async function make(code, spec) {
  await engine.createPart(0, spec.kind, "none");
  if (spec.preset) engine.setPreset(0, spec.kind, spec.preset);
  for (const [id, v] of Object.entries(spec.knobs ?? {})) engine.setParam(0, id, v);
  const effects = {};
  for (const [e, numbers] of Object.entries(spec.fx ?? {})) effects[e] = { ...numbers };
  await engine.setEffects(0, effects);
  const own = spec.knobs ?? {};
  engine.setParam(0, "gain", 20 * Math.log10(0.8));
  engine.setParam(0, "pan", 0);
  engine.setParam(0, "lowpass.cutoff", 20000);
  engine.setParam(0, "lowpass.resonance", 0.2);
  engine.setParam(0, "highpass.cutoff", 20);
  engine.setSend(0, 0.08);
  engine.setParam(0, "delay.mix", 0);
  engine.setParam(0, "delay.time", 0.25);
  engine.setParam(0, "delay.feedback", 0.35);
  if (spec.kind === "synth") {
    if (!("synth.attack" in own)) engine.setParam(0, "synth.attack", 0.005);
    if (!("synth.release" in own)) engine.setParam(0, "synth.release", 0.15);
  }
  engine.setParam(0, "master.gain", Math.min(12, lift));
  await engine.sync();
  render(8);
}

/** Plays the plan and returns the stereo samples of each segment. */
async function hear(spec) {
  const segments = [];
  for (const { keys, hold, tail } of plan(spec.kind)) {
    const total = quanta(hold + tail);
    const left = new Float32Array(total * FRAMES);
    const right = new Float32Array(total * FRAMES);
    let at = 0;
    const sink = (l, r) => {
      left.set(l, at);
      right.set(r, at);
      at += FRAMES;
    };
    for (const key of keys) engine.noteOn(0, key, 0.8);
    await engine.sync();
    const held = quanta(hold);
    render(held, sink);
    for (const key of keys) engine.noteOff(0, key);
    await engine.sync();
    render(total - held, sink);
    segments.push({ left, right });
  }
  return segments;
}

const stats = (segments) => {
  let peak = 0;
  let sum = 0;
  let n = 0;
  let finite = true;
  const levels = [];
  for (const { left, right } of segments) {
    let own = 0;
    for (const channel of [left, right]) {
      for (const v of channel) {
        if (!Number.isFinite(v)) finite = false;
        peak = Math.max(peak, Math.abs(v));
        own += v * v;
      }
    }
    levels.push(Math.sqrt(own / (left.length * 2)));
    sum += own;
    n += left.length * 2;
  }
  return { peak, rms: Math.sqrt(sum / n), finite, levels };
};

/** A coarse look at the sound: the energy in 20 bands, in decibels, and how
 * fast it dies, from the segment with the middle note (or the snare). */
function features(segment) {
  const size = 8192;
  const mono = segment.left.map((v, i) => (v + segment.right[i]) / 2);
  const window = mono.slice(Math.floor(0.05 * RATE), Math.floor(0.05 * RATE) + size);
  const bands = new Array(20).fill(0);
  // A plain DFT at the centres of the bands is slow but small and exact enough.
  for (let b = 0; b < 20; b++) {
    const lo = 80 * Math.pow(2, b / 2.4);
    let energy = 0;
    for (let k = 0; k < 6; k++) {
      const f = lo * Math.pow(2, (k / 6) * (1 / 2.4));
      let re = 0;
      let im = 0;
      const w = (2 * Math.PI * f) / RATE;
      for (let i = 0; i < size; i += 2) {
        const h = 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / size);
        re += window[i] * h * Math.cos(w * i);
        im += window[i] * h * Math.sin(w * i);
      }
      energy += re * re + im * im;
    }
    bands[b] = energy;
  }
  const total = bands.reduce((a, x) => a + x, 0) || 1;
  const spectrum = bands.map((x) => 10 * Math.log10(x / total + 1e-9));
  // The envelope in 50 ms steps, and the time it takes to fall 20 dB.
  const step = Math.floor(0.05 * RATE);
  const env = [];
  for (let i = 0; i + step <= mono.length; i += step) {
    let s = 0;
    for (let j = i; j < i + step; j++) s += mono[j] * mono[j];
    env.push(Math.sqrt(s / step));
  }
  const top = Math.max(...env) || 1;
  const topAt = env.indexOf(top);
  let fall = env.length - topAt;
  for (let i = topAt; i < env.length; i++) {
    if (env[i] < top / 10) {
      fall = i - topAt;
      break;
    }
  }
  let weighted = 0;
  let sumBands = 0;
  bands.forEach((x, i) => {
    weighted += x * i;
    sumBands += x;
  });
  return { spectrum, fall: fall * 0.05, attack: topAt * 0.05, centre: sumBands > 0 ? weighted / sumBands : 0 };
}

const db = (x) => (x > 0 ? 20 * Math.log10(x) : -Infinity);
const rows = [];
const problems = [];
const out = {};
const only = flag("only")?.split(",");
const wavs = flag("wav");
if (wavs) mkdirSync(wavs, { recursive: true });

/** One voice, in an engine of its own: the shared reverb and limiter keep
 * what an earlier voice left in them, which is not what is being measured. */
async function measure(code, spec) {
  await make(code, spec);
  const segments = await hear(spec);
  const s = stats(segments);
  const hash = createHash("sha256");
  for (const { left, right } of segments) {
    hash.update(Buffer.from(left.buffer));
    hash.update(Buffer.from(right.buffer));
  }
  if (wavs) {
    const total = segments.reduce((a, x) => a + x.left.length, 0);
    const inter = new Int16Array(total * 2);
    let at = 0;
    for (const { left, right } of segments) {
      for (let i = 0; i < left.length; i++) {
        inter[at++] = Math.max(-1, Math.min(1, left[i])) * 32767;
        inter[at++] = Math.max(-1, Math.min(1, right[i])) * 32767;
      }
    }
    const header = Buffer.alloc(44);
    header.write("RIFF", 0);
    header.writeUInt32LE(36 + inter.byteLength, 4);
    header.write("WAVEfmt ", 8);
    header.writeUInt32LE(16, 16);
    header.writeUInt16LE(1, 20);
    header.writeUInt16LE(2, 22);
    header.writeUInt32LE(RATE, 24);
    header.writeUInt32LE(RATE * 4, 28);
    header.writeUInt16LE(4, 32);
    header.writeUInt16LE(16, 34);
    header.write("data", 36);
    header.writeUInt32LE(inter.byteLength, 40);
    writeFileSync(join(wavs, `${code}.wav`), Buffer.concat([header, Buffer.from(inter.buffer)]));
  }
  return { code, kit: KITS.has(spec.kind), ...s, ...features(segments[1]), hash: hash.digest("hex").slice(0, 16) };
}

async function close0() {
  const result = await measure(one, voices[one]);
  console.log(JSON.stringify(result));
  await engine.removePart(0);
  await close();
}

if (one) {
  await close0();
  process.exit(0);
} else {
  const codes = Object.keys(voices).filter((c) => !["sampler", "sampler_kit"].includes(voices[c].kind) && (!only || only.includes(c)));
  const jobs = Number(flag("jobs") ?? 2);
  const results = new Map();
  let next = 0;
  const arg = [fileURLToPath(import.meta.url), ...process.argv.slice(2).filter((a) => !a.startsWith("--only=") && !a.startsWith("--json=") && !a.startsWith("--wav="))];
  if (wavs) arg.push(`--wav=${wavs}`);
  const worker = async () => {
    while (next < codes.length) {
      const code = codes[next++];
      const text = await new Promise((resolve, reject) => {
        execFile(process.execPath, [...arg, `--one=${code}`], { maxBuffer: 1 << 26 }, (e, out) => (e ? reject(new Error(`${code}: ${e.message}`)) : resolve(out)));
      });
      results.set(code, JSON.parse(text.trim().split("\n").pop()));
    }
  };
  await Promise.all(Array.from({ length: jobs }, worker));
  for (const code of codes) {
    const r = results.get(code);
    rows.push(r);
    out[code] = { peak: r.peak, rms: r.rms, hash: r.hash };
    if (!r.finite) problems.push(`${code}: a sample is not a finite number`);
    if (r.peak >= 1) problems.push(`${code}: clipped (peak ${db(r.peak).toFixed(2)} dBFS)`);
    // Every segment must sound, except what a voice cannot play: a kit has
    // no keys for some percussion, an 808 is silent far from its range.
    const needed = r.kit ? [0, 1, 2] : [1];
    for (const i of needed) if (r.levels[i] < 1e-4) problems.push(`${code}: silent in segment ${i}`);
  }
}
// A voice's level against the rest: the engine brings its instruments to one
// loudness, and the numbers of a voice move it a little; far from the others
// is a voice to set again.
const pitched = rows.filter((r) => !r.kit).map((r) => db(r.rms)).sort((a, b) => a - b);
const kits = rows.filter((r) => r.kit).map((r) => db(r.rms)).sort((a, b) => a - b);
const middle = (xs) => xs[Math.floor(xs.length / 2)];
for (const r of rows) {
  const centre = r.kit ? middle(kits) : middle(pitched);
  r.level = db(r.rms) - centre;
  if (Math.abs(r.level) > 12) problems.push(`${r.code}: ${r.level.toFixed(1)} dB from the middle voice's level`);
}

// Two voices that are one sound: their spectra and falls are nearly the same.
const distance = (a, b) => {
  let d = 0;
  for (let i = 0; i < 20; i++) d += (a.spectrum[i] - b.spectrum[i]) ** 2;
  return Math.sqrt(d / 20) + Math.abs(Math.log2((a.fall + 0.05) / (b.fall + 0.05))) * 2;
};
for (const r of rows) {
  let best = null;
  for (const o of rows) {
    if (o === r || o.kit !== r.kit) continue;
    const d = distance(r, o);
    if (!best || d < best.d) best = { d, code: o.code };
  }
  r.nearest = best;
}
const twins = Number(flag("twins") ?? 0.5);

console.log("| voice | peak dBFS | level vs middle (dB) | centre | attack s | fall s | nearest voice | distance |");
console.log("|---|---|---|---|---|---|---|---|");
for (const r of rows) {
  console.log(
    `| ${r.code} | ${db(r.peak).toFixed(1)} | ${r.level.toFixed(1)} | ${r.centre.toFixed(1)} | ${r.attack.toFixed(2)} | ${r.fall.toFixed(2)} | ${r.nearest?.code ?? ""} | ${r.nearest?.d.toFixed(2) ?? ""} |`,
  );
  if (r.nearest && r.nearest.d < twins) problems.push(`${r.code}: sounds like ${r.nearest.code} (distance ${r.nearest.d.toFixed(2)})`);
}
const json = flag("json");
if (json) writeFileSync(json, JSON.stringify(out, null, 1));

assert.deepEqual(problems, [], `some voices do not sound as they should:\n${problems.join("\n")}`);
console.log(`\n${rows.length} voices rendered: none silent, clipped or not a number, none a twin of another.`);
