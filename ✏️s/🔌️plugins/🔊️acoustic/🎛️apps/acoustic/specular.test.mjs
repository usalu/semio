import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { csvParse } from "d3-dsv";
import { createDefaultScene } from "./engine.mjs";
import { createSpecularAnalysis } from "./specular-analysis.mjs";
import { createSpecularController, exportSpecularCsv, specularPairAvailable } from "./specular.mjs";
const sceneSchema = JSON.parse(readFileSync(new URL("./scene.schema.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./specular.schema.json", import.meta.url), "utf8"));

const validate = new Ajv().addSchema(sceneSchema, "scene.schema.json").compile(schema);
const benchmarkMetrics = {
  clarity50: 2.353410362516055,
  clarity80: 5.325239003688789,
  directToReverberant: -11.557082185253345,
  centreTime: 0.05434231265444389,
};

function run(scene, maxOrder, budget) {
  const request = { scene, sourceId: "source-1", receiverId: "receiver-1", maxOrder };
  assert.equal(validate(request), true, JSON.stringify(validate.errors));
  const analysis = createSpecularAnalysis(request);
  let progress;
  let previous = 0;
  do {
    progress = analysis.step(budget);
    assert.ok(progress.completed > previous && progress.completed - previous <= budget);
    previous = progress.completed;
  } while (!progress.result);
  assert.equal(progress.completed, progress.total);
  assert.ok(validate(progress.result), JSON.stringify(validate.errors));
  return progress.result;
}

test("bounded analysis matches the independent 40th-order shoebox benchmark", () => {
  const scene = createDefaultScene();
  scene.sources[0].position = { x: 2.4, y: 2.96, z: 0.93 };
  scene.receivers[0].position = { x: 6.7, y: 4.08, z: 1.89 };
  const result = run(scene, 40, 738);
  assert.equal(result.pathCount, 88641);
  for (const [name, expected] of Object.entries(benchmarkMetrics)) assert.ok(Math.abs(result.broadband[name] - expected) < 1e-6, name);
  assert.ok(Math.abs(result.broadband.definition50 - 1 / (1 + 10 ** (-benchmarkMetrics.clarity50 / 10))) < 1e-7);
  assert.deepEqual(run(scene, 40, 4096), result);
});

test("supports a fully absorptive band and rejects a boundary-mounted pair", () => {
  const scene = createDefaultScene();
  for (const values of Object.values(scene.room.boundaries)) values[0] = 1;
  const result = run(scene, 2, 1);
  assert.equal(result.pathCount, 25);
  assert.deepEqual(result.bands[0], { frequency: 125, clarity50: null, clarity80: null, definition50: 1, directToReverberant: null, centreTime: 0 });
  assert.equal(specularPairAvailable(scene, "source-1", "receiver-1"), true);
  scene.sources[0].position.x = 0;
  assert.equal(specularPairAvailable(scene, "source-1", "receiver-1"), false);
  assert.throws(() => createSpecularAnalysis({ scene, sourceId: "source-1", receiverId: "receiver-1", maxOrder: 2 }), /interior/);
});

test("worker requests report progress and stale jobs cannot replace current results", () => {
  const changes = [];
  const workers = [];
  class WorkerMock {
    constructor(url) {
      assert.match(url.pathname, /specular\.worker\.js$/);
      workers.push(this);
    }
    postMessage(request) { assert.ok(validate(request), JSON.stringify(validate.errors)); }
    terminate() { this.terminated = true; }
  }
  const controller = createSpecularController({ onUpdate: (next) => changes.push(next), WorkerClass: WorkerMock });
  const scene = createDefaultScene();
  controller.start(scene, "source-1", "receiver-1", 2);
  assert.equal(controller.value().status, "running");
  const [first] = workers;
  first.onmessage({ data: { completed: 8, total: 25 } });
  assert.equal(controller.value().completed, 8);
  controller.start(scene, "source-1", "receiver-1", 2);
  assert.equal(first.terminated, true);
  first.onmessage({ data: { completed: 23, total: 25 } });
  assert.equal(controller.value().completed, 0);
  const second = workers[1];
  controller.cancel();
  assert.equal(second.terminated, true);
  assert.equal(controller.value().status, "cancelled");
  controller.clear();
  assert.equal(controller.value(), undefined);
  assert.equal(changes.at(-1), undefined);
});

test("exports full model-aware CSV with safe identifiers and correct units", () => {
  const scene = createDefaultScene();
  for (const values of Object.values(scene.room.boundaries)) values[0] = 1;
  const result = run(scene, 2, 20);
  result.sourceId = '=Source, "A"';
  result.receiverId = "Listener\nB";
  const rows = csvParse(exportSpecularCsv(result));
  assert.equal(rows.length, 7);
  assert.equal(rows[0].model, "specular");
  assert.equal(rows[0].source, "'=Source, \"A\"");
  assert.equal(rows[0].listener, "Listener\nB");
  assert.equal(rows[0]["max reflection order"], "2");
  assert.equal(rows[0]["image paths"], "25");
  assert.equal(rows[0]["frequency (Hz)"], "");
  assert.deepEqual(rows.map(row => row.band), ["broadband", ...Array(6).fill("octave")]);
  assert.equal(rows[1]["frequency (Hz)"], "125");
  assert.equal(rows[1]["D50 (%)"], "100");
  assert.equal(rows[1]["C50 (dB)"], "");
  assert.equal(rows[1]["DRR (dB)"], "");
  assert.equal(Number(rows[0]["Ts (ms)"]), result.broadband.centreTime * 1000);
  assert.equal(Number(rows[2]["DRR (dB)"]), result.bands[1].directToReverberant);
});
