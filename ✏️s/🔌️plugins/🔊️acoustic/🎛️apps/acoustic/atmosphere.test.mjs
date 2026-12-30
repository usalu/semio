import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { createDefaultScene, coverageRow, simulate, validateScene } from "./engine.mjs";
import { applyRoomEvent, changeBetweenScenes, decideRoomEdit } from "./room-domain.mjs";
import { createSpecularAnalysis } from "./specular-analysis.mjs";

const require = createRequire(import.meta.url);
const math = require("mathjs");
const Ajv = require("ajv");
const read = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url)));
const { cases } = read("./atmosphere.fixture.json");
const valid = new Ajv().compile(read("./simulation.schema.json"));

function close(actual, expected, tolerance = 1e-10) {
  assert.ok(Math.abs(actual - expected) < tolerance, `${actual} ≠ ${expected}`);
}

function longRoom() {
  const scene = createDefaultScene();
  scene.room.width = 100;
  scene.receivers[0].position = { x: 82, y: 6, z: 1.7 };
  return scene;
}

test("1 kHz atmospheric attenuation matches the published coefficients", () => {
  for (const { temperature, relativeHumidity, reference1000DbPerKm } of cases) {
    const scene = createDefaultScene();
    Object.assign(scene.room, { temperature, relativeHumidity, airAbsorption: true });
    const output = simulate(scene);
    assert.ok(valid(output), JSON.stringify(valid.errors));
    const actual = output.bands.find(({frequency}) => frequency === 1000).airAttenuationDbPerMeter;
    close(1000 * actual, reference1000DbPerKm, reference1000DbPerKm * 0.01);
  }
});

test("distance-weighted air attenuation reaches the direct path, reflections and coverage", () => {
  const scene = longRoom();
  const baseline = simulate(scene);
  scene.room.airAbsorption = true;
  const modeled = simulate(scene);
  const old = baseline.pairs[0], current = modeled.pairs[0];
  const compare = (neutral, attenuated) => {
    close(neutral.distance, attenuated.distance);
    for (const [index, band] of modeled.bands.entries()) {
      const expected = -band.airAttenuationDbPerMeter * neutral.distance;
      const measured = 10 * math.log10(attenuated.bands[index] / neutral.bands[index]);
      close(measured, expected);
    }
  };
  compare(old.direct, current.direct);
  for (const [index, reflection] of current.reflections.entries()) compare(old.reflections[index], reflection);
  assert.ok(current.direct.bands.at(-1) / old.direct.bands.at(-1) < 0.7);
  const [sample] = coverageRow(scene, scene.sources[0].id, {height:1.5, columns:1, rows:1}, 0);
  const check = structuredClone(scene);
  check.receivers[0].position = {x:sample.x, y:sample.y, z:1.5};
  close(sample.relativeDirectLevel, 10 * math.log10(4 * Math.PI * simulate(check).pairs[0].direct.energy));
});

test("air adds an independent decay rate, including in an ideally reflective room", () => {
  const scene = longRoom();
  const baseline = simulate(scene);
  scene.room.airAbsorption = true;
  const corrected = simulate(scene);
  for (const [index, band] of corrected.bands.entries()) {
    const airRate = corrected.speedOfSound * band.airAttenuationDbPerMeter / 60;
    close(1 / band.rt60, 1 / baseline.bands[index].rt60 + airRate);
    close(1 / band.eyringRt60, 1 / baseline.bands[index].eyringRt60 + airRate);
    assert.ok(corrected.pairs[0].late[index].energy < baseline.pairs[0].late[index].energy);
  }
  for (const absorption of Object.values(scene.room.boundaries)) absorption.fill(0);
  const losslessWalls = simulate(scene);
  for (const band of losslessWalls.bands) {
    close(band.rt60, 60 / (losslessWalls.speedOfSound * band.airAttenuationDbPerMeter));
    close(band.eyringRt60, band.rt60);
  }
  scene.room.airAbsorption = false;
  assert.ok(simulate(scene).bands.every((band) => band.rt60 === null && band.airAttenuationDbPerMeter === 0));
});

test("bounded image traversal uses air loss beyond second order", () => {
  const scene = longRoom();
  const run = () => {
    const job = createSpecularAnalysis({ scene, sourceId: "source-1", receiverId: "receiver-1", maxOrder: 18 });
    let outcome;
    do { outcome = job.step(); } while (!outcome.result);
    return outcome.result;
  };
  const neutral = run();
  scene.room.airAbsorption = true;
  const corrected = run();
  assert.equal(corrected.pathCount, neutral.pathCount);
  assert.ok(corrected.bands.at(-1).directToReverberant > neutral.bands.at(-1).directToReverberant);
});

test("air settings apply as one validated and replayable room event", () => {
  const scene = createDefaultScene();
  const next = structuredClone(scene);
  Object.assign(next.room, { relativeHumidity: 34.5, airAbsorption: true });
  const change = { type: "setAirAbsorption", relativeHumidity: 34.5, airAbsorption: true };
  assert.deepEqual(changeBetweenScenes(scene, next), change);
  const state = {revision:4, scene};
  const event = decideRoomEdit(state, {expectedRevision:4, change});
  assert.deepEqual(applyRoomEvent(state, event), {revision:5,scene:next});
  for (const invalid of [{relativeHumidity:9.9}, {relativeHumidity:100.1}, {relativeHumidity:NaN}, {airAbsorption:0}]) {
    assert.equal(decideRoomEdit(state, {expectedRevision:4, change:{...change,...invalid}}),null);
  }
  delete next.room.airAbsorption;
  assert.ok(validateScene(next).length);
});
