// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// Runs a vendored copy of Manguebyte's browser engine in Node, through its
// own engine.js and worklet.js, with a stand-in for the browser's
// AudioWorklet and for the AudioContext, so that a script can drive it the
// way the editor does and render what it plays. Used by engine-smoke.mjs and
// engine-compare.mjs. One engine to a process: worklet.js registers its
// processor once.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const RATE = 48000;
export const QUANTUM = 128;

/** Starts the engine of the folder `dir` (engine.js, worklet.js and
 * manguebyte_web.wasm). `render(quanta, sink)` runs the audio thread for
 * that many render quanta, calling `sink(left, right)` with each one's
 * samples when it is given. */
export async function startEngine(dir) {
  let nextPort = null;
  let Processor = null;
  let processor = null;
  globalThis.sampleRate = RATE;
  globalThis.currentFrame = 0;
  globalThis.registerProcessor = (_name, registered) => (Processor = registered);
  globalThis.AudioWorkletProcessor = class {
    constructor() {
      this.port = nextPort;
    }
  };

  const library = await import(pathToFileURL(join(dir, "engine.js")).href);
  await import(pathToFileURL(join(dir, "worklet.js")).href);

  const context = {
    sampleRate: RATE,
    // Not "running", so the worklet decodes samples as they arrive.
    state: "suspended",
    get currentTime() {
      return globalThis.currentFrame / RATE;
    },
    audioWorklet: { addModule: async () => {} },
  };
  class Node {
    constructor(_context, _name, options) {
      const channel = new MessageChannel();
      this.port = channel.port1;
      nextPort = channel.port2;
      processor = new Processor(options);
    }
  }

  // loadSfz fetches the voice and its samples; here they are files.
  globalThis.fetch = async (href) => {
    const bytes = new Uint8Array(readFileSync(fileURLToPath(href)));
    return { ok: true, status: 200, arrayBuffer: async () => bytes.buffer };
  };

  const engine = await library.ManguebyteEngine.create(context, {
    wasm: new Uint8Array(readFileSync(join(dir, "manguebyte_web.wasm"))),
    AudioWorkletNode: Node,
  });

  const output = [new Float32Array(QUANTUM), new Float32Array(QUANTUM)];
  function render(quanta, sink) {
    for (let q = 0; q < quanta; q++) {
      processor.process([], [output], {});
      if (sink) sink(output[0], output[1]);
      globalThis.currentFrame += QUANTUM;
    }
  }

  async function close() {
    await engine.close();
    processor.port.close();
  }

  return { engine, library, render, close };
}
