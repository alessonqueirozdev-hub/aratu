// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// Hears two builds of Manguebyte's browser engine on the same music: some
// of the repository's examples are compiled with the language, and their
// events are played into each engine the way the editor plays them (the
// sound of every part, its effects and numbers, the notes, the drums, the
// parameters that move, the tempo), for the first bars of the piece. Each
// render is kept as a WAV, to listen to, and compared with the other by
// peak, RMS and the largest difference between samples. It fails when a
// piece goes silent or its RMS moves by more than a decibel; differences in
// the last bits are reported and expected.
//
//   node scripts/engine-compare.mjs render <engine folder> <output folder>
//   node scripts/engine-compare.mjs compare <old output> <new output>
//
// `render` needs public/aratu.wasm (npm run wasm); the engine folder has
// engine.js, worklet.js and manguebyte_web.wasm, as public/manguebyte/ does.
// The editor's tables are read from src/audio.ts, as engine-smoke.mjs does.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { QUANTUM, RATE, startEngine } from "./engine-host.mjs";

const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const repo = join(web, "..");
const pub = join(web, "public");

/** Pieces that between them use the sampler (a piano, a drum kit), modelled
 * strings, winds and a choir, the synthesizers, the drum machine, and
 * effects. */
const PIECES = ["sound", "form", "chamber", "melody", "g-funk"];
const BARS = 8;
/** Seconds of tail after the last bar, and of silence before the first. */
const TAIL = 2.5;
const LEAD = 0.1;
const SEED = 7;
/** Render quanta between two rounds of scheduling, and how far ahead (in
 * seconds) events are handed to the engine. */
const CHUNK = 64;
const AHEAD = 1;

const [mode, ...args] = process.argv.slice(2);

if (mode === "render") {
  const [dir, out] = args;
  for (const id of PIECES) {
    execFileSync(process.execPath, [fileURLToPath(import.meta.url), "piece", dir, out, id], { stdio: "inherit" });
  }
} else if (mode === "piece") {
  await renderPiece(...args);
} else if (mode === "compare") {
  compare(...args);
} else {
  console.error("usage: engine-compare.mjs render <engine folder> <output> | compare <old output> <new output>");
  process.exit(2);
}

async function renderPiece(dir, out, id) {
  const audio = readFileSync(join(web, "src", "audio.ts"), "utf8");
  const table = (name) => {
    const found = audio.match(new RegExp(`^const ${name}\\b[^=]*= (\\{\\n[\\s\\S]*?\\n\\});$`, "m"));
    assert.ok(found, `src/audio.ts has no table ${name}`);
    return new Function(`return ${found[1]};`)();
  };
  const voices = table("MB_VOICES");
  const drums = table("MB_DRUMS");
  const percussion = table("PERC_KEYS");
  const tubeParams = table("TUBE_PARAMS");
  const tube = new Function(`return ${audio.match(/^const TUBE = (\{[^}]*\});/m)?.[1]};`)();
  const lift = Number(audio.match(/^const MB_LIFT = (-?[\d.]+);/m)?.[1]);
  assert.ok(Number.isFinite(lift), "src/audio.ts has no MB_LIFT");
  const effectNames = new Set(
    [...(audio.match(/const MB_EFFECTS = new Set\(\[([\s\S]*?)\]\)/)?.[1] ?? "").matchAll(/"([a-z]+)"/g)].map((m) => m[1]),
  );
  assert.ok(effectNames.has("delay"), "MB_EFFECTS was not read");
  const kits = new Set(["drums", "sampler_kit", "analog_kit", "drum_kit"]);

  // The language.
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const { instance } = await WebAssembly.instantiate(readFileSync(join(pub, "aratu.wasm")), {});
  const x = instance.exports;
  const withText = (text, f) => {
    const bytes = encoder.encode(text);
    const ptr = x.aratu_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
    try {
      return f(ptr, bytes.length);
    } finally {
      x.aratu_free(ptr, bytes.length);
    }
  };
  const read = () => JSON.parse(decoder.decode(new Uint8Array(x.memory.buffer, x.aratu_out_ptr(), x.aratu_out_len())));
  const source = readFileSync(join(repo, "examples", `${id}.aratu`), "utf8");
  const handle = withText(source, (p, n) => x.aratu_compile(p, n, 1));
  const program = read();
  assert.equal(program.ok, true, `${id}.aratu does not compile`);
  withText("", (p, n) => x.aratu_render(handle, 1, 0, 1 + BARS, 1, SEED, p, n));
  const { events, bars } = read();
  assert.ok(events.length > 0 && bars.length > 0, `${id}: nothing to play`);
  x.aratu_release(handle);

  // The engine.
  const { engine, render, close } = await startEngine(dir);
  const base = pathToFileURL(`${pub}/`).href;
  const notes = { skipped: [], events: events.length };
  const chains = new Map();
  const loads = [];
  let nextIndex = 0;
  let next = 0;

  /** The editor's mbChain: the effects a chain names, switched on. */
  async function setChain(c) {
    const effects = {};
    const own = voices[c.voice]?.fx ?? {};
    for (const [e, numbers] of Object.entries(own)) effects[e] = { ...numbers };
    for (const e of c.effects) {
      if (e === "tube") effects.drive ??= { ...tube };
      else if (e === "drive") effects.drive = { ...own.drive };
      else if (effectNames.has(e)) effects[e] = { ...own[e] };
    }
    await engine.setEffects(c.index, effects);
  }

  /** The editor's mbParam: a number of the language, in the engine's terms. */
  function setParam(c, id, v, when) {
    const i = c.index;
    switch (id) {
      case "volume":
        engine.setParam(i, "gain", v > 0 ? Math.max(-60, 20 * Math.log10(v)) : -60, when);
        return;
      case "reverb.mix":
        engine.setSend(i, v, when);
        return;
      case "attack":
      case "release":
        if (c.kind === "synth" && !(id in (voices[c.voice]?.knobs ?? {}))) engine.setParam(i, `synth.${id}`, v / 1000, when);
        return;
      case "highpass.cutoff":
        engine.setParam(i, id, Math.max(20, v), when);
        return;
      case "tube.drive":
      case "tube.output":
      case "tube.mix":
        engine.setParam(i, tubeParams[id], v, when);
        return;
      case "master.gain":
        engine.setParam(i, id, Math.min(12, v + lift), when);
        return;
      default:
        engine.setParam(i, id, v, when);
    }
  }

  /** A Manguebyte part for a voice, with what it plays loaded. */
  async function makePart(voice, spec, effects) {
    const c = { voice, kind: spec.kind, index: nextIndex++, effects: [...effects], configured: new Map() };
    await engine.createPart(c.index, spec.kind, "none");
    if (spec.preset) engine.setPreset(c.index, spec.kind, spec.preset);
    for (const [key, value] of Object.entries(spec.knobs ?? {})) engine.setParam(c.index, key, value);
    if (spec.kind === "sampler" || spec.kind === "sampler_kit") {
      const loading = engine.loadSfz(c.index, `samples/${voice}/voice.sfz`, { base });
      await loading;
      if (loading.normalized) loads.push(loading.normalized);
    }
    await setChain(c);
    return c;
  }

  // The editor's configurePart: the voice a part's chain names, or the one
  // its instrument gets, its effects, the defaults and the numbers written.
  for (const part of program.parts) {
    const head = part.chain[0] ?? "";
    const known = head.includes(".") || head in voices || existsSync(join(pub, "samples", head, "voice.sfz"));
    const isBass = /bass|baixo|bajo/i.test(part.name);
    const voice = known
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
    const sampled = existsSync(join(pub, "samples", voice, "voice.sfz"));
    const spec = voices[voice] ?? (sampled ? { kind: "sampler" } : null);
    if (!spec) {
      notes.skipped.push(`${part.name}: ${voice} is not played by the engine`);
      continue;
    }
    const effects = part.chain.filter((n) => effectNames.has(n) || n === "reverb");
    const c = await makePart(voice, spec, effects);
    if (part.percussion) c.perc = await makePart("percussion", { kind: "drum_kit", preset: "acoustic" }, effects);
    const defaults = [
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
    for (const p of [...defaults, ...program.params, ...part.params]) {
      c.configured.set(p.id, p.value);
      setParam(c, p.id, p.value);
      if (c.perc) setParam(c.perc, p.id, p.value);
    }
    chains.set(part.name, c);
  }
  assert.ok(chains.size > 0, `${id}: no part is played by the engine`);

  // The measure of each sampled voice's loudness takes some render quanta.
  let pending = loads.length;
  for (const done of loads) done.then(() => pending--, () => pending--);
  for (let i = 0; i < 150 && pending > 0; i++) {
    render(32);
    await new Promise((resolve) => setImmediate(resolve));
  }
  render(100);

  // Everything that happens, in time: the events, and the tempo at each bar.
  const start = globalThis.currentFrame / RATE + LEAD;
  const first = chains.values().next().value;
  const items = [];
  let beatsBefore = 0;
  for (const bar of bars) {
    const before = beatsBefore;
    beatsBefore += bar.beats;
    items.push({
      time: bar.start,
      run: () => {
        setParam(first, "master.tempo", bar.bpm, start + bar.start);
        setParam(first, "master.beat", before, start + bar.start);
      },
    });
  }
  for (const e of events) items.push({ time: e.time, run: () => play(e, start + e.time) });
  items.sort((a, b) => a.time - b.time);

  async function play(e, when) {
    if (e.param !== undefined && e.value !== undefined) {
      const targets = e.part === "all" ? [...chains.values()] : [chains.get(e.part)].filter(Boolean);
      for (const c of targets) {
        const value = e.reset ? c.configured.get(e.param) : e.value;
        if (value === undefined) continue;
        // A `build` opens a highpass on a part whose chain names none.
        if (e.param.startsWith("highpass.") && !c.effects.includes("highpass")) {
          c.effects.push("highpass");
          await setChain(c);
          if (c.perc) {
            c.perc.effects.push("highpass");
            await setChain(c.perc);
          }
        }
        setParam(c, e.param, value, when);
        if (c.perc) setParam(c.perc, e.param, value, when);
      }
      return;
    }
    const c = chains.get(e.part);
    if (!c) return;
    const velocity = Math.max(0.01, Math.min(1, e.vel / 127));
    const accent = e.acc === 1;
    if (e.drum) {
      let own;
      if (c.kind === "drum_kit") own = drums[e.drum] ?? percussion[e.drum];
      else if (c.kind === "analog_kit" && e.drum === "clap") own = 39;
      else if (kits.has(c.kind)) own = drums[e.drum];
      if (own !== undefined) engine.noteOn(c.index, own, velocity, when, 0, accent);
      else if (c.perc && percussion[e.drum] !== undefined) engine.noteOn(c.perc.index, percussion[e.drum], velocity, when, 0, accent);
    } else if (e.note !== undefined && !kits.has(c.kind)) {
      engine.noteOn(c.index, e.note, velocity, when, 0, accent);
      engine.noteOff(c.index, e.note, when + Math.max(e.dur, 0.02));
    }
  }

  // Play it, handing the engine what falls in the next second as it goes.
  const quanta = Math.ceil(((bars[bars.length - 1].end + TAIL + LEAD) * RATE) / QUANTUM);
  const left = new Float32Array(quanta * QUANTUM);
  const right = new Float32Array(quanta * QUANTUM);
  let at = 0;
  const sink = (l, r) => {
    left.set(l, at);
    right.set(r, at);
    at += QUANTUM;
  };
  for (let q = 0; q < quanta; q += CHUNK) {
    const horizon = (q * QUANTUM) / RATE + AHEAD + (CHUNK * QUANTUM) / RATE;
    while (next < items.length && items[next].time < horizon) await items[next++].run();
    await engine.sync();
    render(Math.min(CHUNK, quanta - q), sink);
  }
  await close();

  mkdirSync(join(out, "raw"), { recursive: true });
  mkdirSync(join(out, "wav"), { recursive: true });
  mkdirSync(join(out, "notes"), { recursive: true });
  const inter = new Float32Array(left.length * 2);
  for (let i = 0; i < left.length; i++) {
    inter[2 * i] = left[i];
    inter[2 * i + 1] = right[i];
  }
  writeFileSync(join(out, "raw", `${id}.f32`), Buffer.from(inter.buffer));
  writeFileSync(join(out, "wav", `${id}.wav`), wav16(inter));
  writeFileSync(join(out, "notes", `${id}.json`), JSON.stringify(notes));
  console.log(`${id}: ${(left.length / RATE).toFixed(1)} s, ${events.length} events, ${chains.size} parts`);
}

/** 16-bit stereo PCM, the way every audio program reads it. */
function wav16(samples) {
  const bytes = samples.length * 2;
  const view = new DataView(new ArrayBuffer(44 + bytes));
  const text = (at, s) => [...s].forEach((ch, i) => view.setUint8(at + i, ch.charCodeAt(0)));
  text(0, "RIFF");
  view.setUint32(4, 36 + bytes, true);
  text(8, "WAVEfmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 2, true);
  view.setUint32(24, RATE, true);
  view.setUint32(28, RATE * 4, true);
  view.setUint16(32, 4, true);
  view.setUint16(34, 16, true);
  text(36, "data");
  view.setUint32(40, bytes, true);
  for (let i = 0; i < samples.length; i++) {
    const s = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(44 + 2 * i, Math.round(s * 32767), true);
  }
  return Buffer.from(view.buffer);
}

function compare(oldOut, newOut) {
  const db = (x) => (x > 0 ? (20 * Math.log10(x)).toFixed(2) : "-inf");
  const load = (dir, id) => {
    const b = readFileSync(join(dir, "raw", `${id}.f32`));
    return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
  };
  const stats = (s) => {
    let peak = 0;
    let sum = 0;
    for (const v of s) {
      if (!Number.isFinite(v)) return null;
      peak = Math.max(peak, Math.abs(v));
      sum += v * v;
    }
    return { peak, rms: Math.sqrt(sum / s.length) };
  };
  const failures = [];
  const rows = [];
  const notes = [];
  for (const id of PIECES) {
    const a = load(oldOut, id);
    const b = load(newOut, id);
    const length = Math.min(a.length, b.length);
    if (a.length !== b.length) failures.push(`${id}: the renders differ in length (${a.length} and ${b.length} samples)`);
    const old = stats(a);
    const now = stats(b);
    if (!old || !now) {
      failures.push(`${id}: a sample is not a finite number`);
      continue;
    }
    let largest = 0;
    let squares = 0;
    for (let i = 0; i < length; i++) {
      const d = Math.abs(a[i] - b[i]);
      largest = Math.max(largest, d);
      squares += d * d;
    }
    const delta = old.rms > 0 && now.rms > 0 ? 20 * Math.log10(now.rms / old.rms) : NaN;
    if (old.rms < 1e-4) failures.push(`${id}: the old engine is silent (RMS ${db(old.rms)} dBFS), nothing to compare`);
    if (now.rms < 1e-4) failures.push(`${id}: the new engine is silent (RMS ${db(now.rms)} dBFS)`);
    if (Math.abs(delta) > 1) failures.push(`${id}: the RMS moved by ${delta.toFixed(2)} dB, more than 1 dB`);
    rows.push(
      `| ${id} | ${db(old.peak)} | ${db(now.peak)} | ${db(old.rms)} | ${db(now.rms)} | ${Number.isNaN(delta) ? "n/a" : delta.toFixed(2)} | ${db(largest)} | ${db(Math.sqrt(squares / length))} |`,
    );
    const file = join(newOut, "notes", `${id}.json`);
    if (existsSync(file)) {
      const { skipped } = JSON.parse(readFileSync(file, "utf8"));
      for (const line of skipped) notes.push(`- ${id}: ${line}`);
    }
  }
  const table = [
    `### Engine sound: old against new (${BARS} bars of each piece, level in dBFS)`,
    "",
    "| piece | peak old | peak new | RMS old | RMS new | RMS change (dB) | largest sample difference | RMS of the difference |",
    "|---|---|---|---|---|---|---|---|",
    ...rows,
    "",
    "The renders are the first bars of the repository's examples, played into each engine the way the editor plays them; the WAVs are in the `sound` artifact. Differences in the last bits are expected; the job fails if a piece goes silent or its RMS moves by more than 1 dB.",
    ...(notes.length > 0 ? ["", "Parts the engine does not play (the editor's stand-in does):", ...notes] : []),
    ...(failures.length > 0 ? ["", "**Failed:**", ...failures.map((f) => `- ${f}`)] : []),
    "",
  ].join("\n");
  console.log(table);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, table);
  if (failures.length > 0) process.exit(1);
}
