import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { coverageRow, createDefaultScene, simulate, validateScene } from "./engine.mjs";
import { decideRoomEdit, applyRoomEvent, changeBetweenScenes } from "./room-domain.mjs";
import { createSpecularAnalysis } from "./specular-analysis.mjs";

const require = createRequire(import.meta.url);
const math = require("mathjs");
const Ajv = require("ajv");
const read = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url)));
const { cases } = read("./directivity.fixture.json");
const validate = new Ajv().compile(read("./scene.schema.json"));
const coordinates = ({ x, y, z }) => [x, y, z];
const close = (actual, expected, message) => assert.ok(Math.abs(actual - expected) <= 1e-10 * Math.max(Math.abs(expected), 1e-10), message + ": " + actual + " vs " + expected);

function gain(source, target) {
  if (source.directivity === "omni") return 1;
  const vector = math.subtract(coordinates(target), coordinates(source.position));
  const angle = math.unit(source.heading, "deg").toNumber("rad");
  const cosine = math.dot([Math.sin(angle), Math.cos(angle), 0], vector) / math.norm(vector);
  const amplitude = 0.505 + 0.495 * cosine;
  return amplitude ** 2 / (0.505 ** 2 + 0.495 ** 2 / 3);
}

function caseScene({ source, receiver, heading, directivity }) {
  const scene = createDefaultScene();
  Object.assign(scene.sources[0], { position: source, heading, directivity });
  scene.receivers[0].position = receiver;
  return scene;
}

test("source radiation uses the physical departure direction and keeps diffuse power fixed", () => {
  for (const fixture of cases) {
    const scene = caseScene(fixture);
    const source = scene.sources[0];
    const directional = simulate(scene).pairs[0];
    assert.ok(validate(scene), JSON.stringify(validate.errors));
    const baseline = structuredClone(scene);
    baseline.sources[0].directivity = "omni";
    const reference = simulate(baseline).pairs[0];
    const directions = [scene.receivers[0].position, ...directional.reflections.map(({ points }) => points[0])];
    const paths = [directional.direct, ...directional.reflections];
    assert.ok(paths.some((path) => path.order === 2));
    const isotropic = [reference.direct, ...reference.reflections];
    for (const [index, path] of paths.entries()) {
      assert.equal(path.delay, isotropic[index].delay);
      const ratio = gain(source, directions[index]);
      for (const [band, energy] of path.bands.entries()) close(energy, isotropic[index].bands[band] * ratio, fixture.id);
    }
    assert.deepEqual(directional.late, reference.late);
  }
  const front = simulate(caseScene(cases[0])).pairs[0].direct.energy;
  const rear = simulate(caseScene(cases[1])).pairs[0].direct.energy;
  close(10 * Math.log10(front / rear), 40, "front to rear dB");
});

test("coverage samples the same normalized source radiation and finite rear level", () => {
  const scene = caseScene(cases[0]);
  const grid = {height: scene.sources[0].position.z, columns: 2, rows: 1};
  const source = scene.sources[0];
  source.position.x = 5;
  const points = coverageRow(scene, source.id, grid, 0);
  assert.equal(points.length, 2);
  assert.ok(points.every((point) => Number.isFinite(point.relativeDirectLevel)));
  close(points[1].relativeDirectLevel - points[0].relativeDirectLevel, 40, "mirrored cells");
});

test("order-two unfolded images agree with individually folded paths", () => {
  const scene = caseScene(cases[2]);
  const sourceId = scene.sources[0].id;
  const receiverId = scene.receivers[0].id;
  const pair = simulate(scene).pairs[0];
  const result = createSpecularAnalysis({ scene, sourceId, receiverId, maxOrder: 2 }).step().result;
  assert.equal(pair.reflections.length, result.pathCount - 1);
  const reflected = math.sum(pair.reflections.map((path) => path.energy));
  close(result.broadband.directToReverberant, 10 * Math.log10(pair.direct.energy / reflected), "specular DRR");
});

test("source directivity is a revisioned edit and the field is required in portable scenes", () => {
  const original = createDefaultScene();
  const next = structuredClone(original);
  Object.assign(next.sources[0], {heading: 43.5, directivity: "cardioid"});
  const change = {type: "setSourceDirectivity", id: original.sources[0].id, heading: 43.5, directivity: "cardioid"};
  assert.deepEqual(changeBetweenScenes(original, next), change);
  const state = {revision: 4, scene: original};
  const event = decideRoomEdit(state, {expectedRevision: 4, change});
  assert.deepEqual(applyRoomEvent(state, event), {revision: 5, scene: next});
  for (const bad of [{heading: 181}, {directivity: "unknown"}, {heading: NaN}]) {
    assert.equal(decideRoomEdit(state, {expectedRevision: 4, change: {...change, ...bad}}), null);
  }
  delete next.sources[0].directivity;
  assert.equal(validate(next), false);
  assert.ok(validateScene(next).length);
});
