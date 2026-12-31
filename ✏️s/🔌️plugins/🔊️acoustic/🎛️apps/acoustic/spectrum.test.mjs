import test from "node:test";
import assert from "node:assert/strict";
import { createSpectrumController } from "./spectrum.mjs";

function harness(kind) {
  const renders = [], workers = [], states = [];
  const channels = [new Float32Array([1, 0]), new Float32Array([0.5, 0])];
  const impulse = { sampleRate: 48000, getChannelData: (index) => channels[index] };
  const spectrum = createSpectrumController({
    kind,
    onChange: (value) => states.push(value),
    render: (...args) => new Promise((resolve, reject) => renders.push({ args, resolve, reject })),
    workerFactory: () => {
      const worker = {
        terminate() { this.terminated = true; },
        postMessage(input, transfer) { this.input = structuredClone(input, { transfer }); },
        send(data) { this.onmessage({ data }); },
      };
      workers.push(worker);
      return worker;
    },
  });
  return { channels, impulse, renders, spectrum, states, workers };
}

test("spectrum cancels rendering and suppresses superseded worker messages", async () => {
  const { channels, impulse, renders, spectrum, states, workers } = harness();
  const first = spectrum.start(["first"], ["band"], { heading: 120 });
  assert.equal(renders[0].args[2].heading, 120);
  const second = spectrum.start(["second"], ["band"]);
  assert.equal(renders[0].args[2].signal.aborted, true);
  renders[0].reject(new Error("aborted"));
  await first;
  assert.equal(workers.length, 0);
  renders[1].resolve(impulse);
  await second;
  const worker = workers[0];
  assert.deepEqual(worker.input.left, channels[0]);
  assert.deepEqual(worker.input.right, channels[1]);
  assert.equal(worker.input.sampleRate, 48000);
  assert.equal(channels[0].byteLength, 8);
  worker.send({ type: "progress", progress: 0.6 });
  assert.deepEqual(spectrum.value(), { status: "running", progress: 0.6 });
  spectrum.cancel();
  assert.equal(worker.terminated, true);
  worker.send({ type: "result", result: {} });
  assert.deepEqual(spectrum.value(), { status: "cancelled", progress: 0 });
  spectrum.clear();
  assert.equal(states.at(-1), null);
});

test("clearing an in-flight render keeps the spectrum empty", async () => {
  const { impulse, renders, spectrum, workers } = harness();
  const start = spectrum.start([], []);
  spectrum.clear();
  renders[0].resolve(impulse);
  await start;
  assert.equal(renders[0].args[2].signal.aborted, true);
  assert.equal(spectrum.value(), null);
  assert.deepEqual(workers, []);
});

test("completed spectrum retires its worker and exposes its result", async () => {
  const { impulse, renders, spectrum, workers } = harness();
  const start = spectrum.start([], []);
  renders[0].resolve(impulse);
  await start;
  const result = { sampleRate: 48000, resolutionHz: 10, bands: [] };
  workers[0].send({ type: "result", result });
  assert.deepEqual(spectrum.value(), { status: "complete", progress: 1, result });
  assert.equal(workers[0].terminated, true);
});

test("correlation sends the earliest audible direct arrival to the analysis worker", async () => {
  const { impulse, renders, spectrum, workers } = harness("correlation");
  const start = spectrum.start([{ direct: { delay: 0.081 } }, { direct: { delay: 0.012 } }], []);
  renders[0].resolve(impulse);
  await start;
  assert.equal(workers[0].input.kind, "correlation");
  assert.equal(workers[0].input.onsetSeconds, 0.012);
  spectrum.cancel();
});
