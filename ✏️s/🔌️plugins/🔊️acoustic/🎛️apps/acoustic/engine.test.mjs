import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { createDefaultScene, validateScene, simulate, sampleDecay, estimateDecay, coverageRow, schroederFrequencyHz } from "./engine.mjs";
const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const math = require("mathjs");
const schema = JSON.parse(readFileSync(new URL("./scene.schema.json", import.meta.url)));
const fixture = JSON.parse(readFileSync(new URL("./scene.fixture.json", import.meta.url)));
const near = (a, b) => assert.ok(math.abs(math.subtract(a, b)) < 1e-10, `${a} != ${b}`);
test("Schroeder frequency agrees with shared cases and an independent math implementation", () => {
  const cases = JSON.parse(readFileSync(new URL("./schroeder-frequency.fixture.json", import.meta.url)));
  for (const entry of cases) {
    const { volume, rt60At500Hz, rt60At1000Hz, expectedHz } = entry;
    const actual = schroederFrequencyHz(volume, rt60At500Hz, rt60At1000Hz);
    if (expectedHz === null) {
      assert.equal(actual, null, entry.name);
      continue;
    }
    near(actual, expectedHz);
    near(actual, math.multiply(2000, math.sqrt(math.divide(math.mean(rt60At500Hz, rt60At1000Hz), volume))));
  }
  assert.equal(schroederFrequencyHz(Infinity, 1, 1), null);
  const scene = structuredClone(fixture.scene);
  const analysis = simulate(scene);
  near(analysis.schroederFrequencyHz, 2000 * math.sqrt(math.mean(analysis.bands[2].rt60, analysis.bands[3].rt60) / analysis.volume));
  scene.room.airAbsorption = false;
  for (const band of Object.values(scene.room.boundaries)) band.fill(0);
  assert.equal(simulate(scene).schroederFrequencyHz, null);
});
test("scene follows an independent JSON schema validator", () => {
  const valid = new Ajv().compile(schema);
  assert.equal(valid(fixture.scene), true);
  assert.equal(valid(createDefaultScene()), true);
  const broken = structuredClone(fixture.scene);
  broken.room.boundaries.left[0] = 2;
  assert.equal(valid(broken), false);
  assert.ok(validateScene(broken).length);
});
test("room and first order paths match the shared fixture", () => {
  const { scene, expected } = fixture;
  const result = simulate(scene);
  near(result.volume, expected.volume);
  near(result.surfaceArea, expected.surfaceArea);
  for (const band of result.bands) {
    near(band.absorptionArea, expected.absorptionArea);
    near(band.rt60, expected.rt60);
  }
  const pair = result.pairs[0];
  near(pair.distance, expected.directDistance);
  near(pair.direct.energy, 1 / (4 * math.pi * 4));
  for (const [boundary, distance] of Object.entries({ left: expected.leftDistance, right: expected.rightDistance, front: expected.frontDistance, floor: expected.floorDistance })) {
    const path = pair.reflections.find((path) => path.order === 1 && path.boundaries[0] === boundary);
    near(path.distance, distance);
    near(path.energy, 0.8 / (4 * math.pi * distance ** 2));
    near(path.delay, distance / 343);
    near(math.norm(Object.values(path.direction)), 1);
  }
});
test("validation and degenerate acoustics remain explicit", () => {
  const scene = structuredClone(fixture.scene);
  scene.room.boundaries = Object.fromEntries(Object.keys(scene.room.boundaries).map((k) => [k, Array(6).fill(0)]));
  assert.equal(simulate(scene).bands[0].rt60, null);
  scene.receivers[0].position.x = 11;
  assert.ok(validateScene(scene).length);
  assert.throws(() => simulate(scene));
  scene.receivers[0].position = { ...scene.sources[0].position };
  assert.ok(validateScene(scene).length);
});
test("every source receiver pair is calculated independently", () => {
  const scene = structuredClone(fixture.scene);
  scene.sources.push({ id: "s2", position: { x: 3, y: 2, z: 1 }, power: 2, heading: 0, directivity: "omni" });
  scene.receivers.push({ id: "r2", position: { x: 7, y: 6, z: 2 }, heading: 120 });
  const pairs = simulate(scene).pairs;
  assert.equal(pairs.length, 4);
  assert.deepEqual(pairs.map((pair) => pair.receiverHeading), [0, 120, 0, 120]);
  scene.sources[1].id = "s";
  assert.ok(validateScene(scene).length);
});

test("diffuse tail uses room constant and clarity integrates modeled energy", () => {
  const { scene, expected } = fixture;
  const pair = simulate(scene).pairs[0];
  const tailEnergy = (1 - expected.absorptionArea / expected.surfaceArea) / (math.pi * expected.absorptionArea);
  for (const tail of pair.late) {
    near(tail.energy, tailEnergy);
    near(tail.start, pair.direct.delay + 0.08);
    near(tail.rt60, expected.rt60);
  }
  const paths = [pair.direct, ...pair.reflections];
  const early = paths.filter((path) => path.delay <= pair.direct.delay + 0.05).reduce((sum, path) => sum + path.energy, 0);
  const total = paths.reduce((sum, path) => sum + path.energy, 0) + tailEnergy;
  near(pair.clarity50, 10 * math.log10(early / (total - early)));
  near(pair.direct.direction.x, -1);
  near(pair.reflections.find((path) => path.order === 1 && path.boundaries[0] === "right").direction.x, 1);
  const doubled = structuredClone(scene);
  doubled.sources[0].power = 2;
  const louder = simulate(doubled).pairs[0];
  near(louder.late[0].energy, 2 * tailEnergy);
  near(louder.clarity50, pair.clarity50);
});

test("operating limits reject unbounded scenes and keep nearby responses finite", () => {
  const valid = new Ajv().compile(schema);
  const scene = createDefaultScene();
  scene.room.width = 101;
  assert.equal(valid(scene), false);
  assert.throws(() => simulate(scene));
  scene.room.width = 10;
  const source = scene.sources[0];
  scene.sources = Array.from({ length: 9 }, (_, index) => ({ ...source, id: String(index) }));
  assert.equal(valid(scene), false);
  assert.throws(() => simulate(scene));
  scene.sources = [source];
  source.position.x = 0;
  scene.receivers[0].position.x = Number.MIN_VALUE;
  scene.room.boundaries.left[0] = Number.MIN_VALUE;
  const pair = simulate(scene).pairs[0];
  assert.ok(Number.isFinite(pair.direct.energy));
  assert.equal(pair.direct.direction.x, -1);
});

test("octave and broadband metrics use integrated early and reverberant energies", () => {
  const scene = structuredClone(fixture.scene);
  scene.room.boundaries.left = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
  const pair = simulate(scene).pairs[0];
  const energies = pair.metricsByBand.map((band, i) => {
    const direct = pair.direct.bands[i];
    const reverberant = math.sum(pair.reflections.map((path) => path.bands[i])) + pair.late[i].energy;
    const early = math.sum([pair.direct, ...pair.reflections].filter((path) => path.delay <= pair.direct.delay + 0.05).map((path) => path.bands[i]));
    near(band.definition50, early / (direct + reverberant));
    near(band.directToReverberant, 10 * math.log10(direct / reverberant));
    near(band.clarity50, 10 * math.log10(early / (direct + reverberant - early)));
    return { direct, reverberant, early };
  });
  const direct = math.sum(energies.map((e) => e.direct));
  const reverberant = math.sum(energies.map((e) => e.reverberant));
  const early = math.sum(energies.map((e) => e.early));
  near(pair.definition50, early / (direct + reverberant));
  near(pair.directToReverberant, 10 * math.log10(direct / reverberant));
  for (const coefficients of Object.values(scene.room.boundaries)) coefficients[0] = 0;
  const lossless = simulate(scene).pairs[0];
  assert.equal(lossless.definition50, null);
  assert.equal(lossless.metricsByBand[0].definition50, null);
  assert.notEqual(lossless.metricsByBand[1].definition50, null);
  for (const coefficients of Object.values(scene.room.boundaries)) coefficients.fill(1);
  const absorbed = simulate(scene).pairs[0];
  assert.equal(absorbed.definition50, 1);
  assert.equal(absorbed.directToReverberant, null);
  assert.equal(absorbed.metricsByBand[0].definition50, 1);
});

test("second-order paths match geometry, specular law and reciprocity", () => {
  const scene = structuredClone(fixture.scene);
  const forward = simulate(scene).pairs[0];
  const known = forward.reflections.find((path) => path.boundaries.join("/") === "left/right");
  near(known.distance, fixture.expected.secondOrder.distance);
  near(known.energy, 0.64 / (4 * math.pi * known.distance ** 2));
  assert.deepEqual(known.points, fixture.expected.secondOrder.points);
  assert.equal(known.order, 2);
  for (const path of [forward.direct, ...forward.reflections]) {
    assert.equal(Object.hasOwn(path, "boundary"), false);
    assert.equal(Object.hasOwn(path, "point"), false);
  }
  assert.ok(forward.reflections.every((p, i, all) => !i || all[i - 1].delay <= p.delay));
  const reverseScene = structuredClone(scene);
  reverseScene.sources[0].position = scene.receivers[0].position;
  reverseScene.receivers[0].position = scene.sources[0].position;
  const reverse = simulate(reverseScene).pairs[0];
  for (const p of forward.reflections.filter((p) => p.order === 2)) {
    const reciprocal = reverse.reflections.find((q) => q.boundaries.join("/") === [...p.boundaries].reverse().join("/"));
    assert.ok(reciprocal);
    near(p.distance, reciprocal.distance);
    near(p.energy, reciprocal.energy);
    const route = [scene.sources[0].position, ...p.points, scene.receivers[0].position];
    const distance = (a, b) => math.norm([a.x - b.x, a.y - b.y, a.z - b.z]);
    near(p.distance, math.sum(route.slice(1).map((v, i) => distance(route[i], v))));
    for (let i = 0; i < 2; i++) {
      const axes = { left: "x", right: "x", front: "y", back: "y", floor: "z", ceiling: "z" };
      const axis = axes[p.boundaries[i]];
      const before = route[i],
        bounce = route[i + 1],
        after = route[i + 2];
      const incoming = distance(before, bounce),
        outgoing = distance(bounce, after);
      for (const key of ["x", "y", "z"]) near((bounce[key] - before[key]) / incoming, ((after[key] - bounce[key]) / outgoing) * (key === axis ? -1 : 1));
      for (const key of ["x", "y", "z"]) near(p.points[i][key], reciprocal.points[1 - i][key]);
    }
  }
});

test("first-order paths exclude wall endpoints and edge bounces", () => {
  const cases = JSON.parse(readFileSync(new URL("./geometry.fixture.json", import.meta.url)));
  const shape = JSON.parse(readFileSync(new URL("./geometry.schema.json", import.meta.url)));
  const validate = new Ajv().compile(shape);
  assert.equal(validate(cases), true, JSON.stringify(validate.errors));
  for (const item of cases.cases) {
    const scene = structuredClone(fixture.scene);
    scene.sources[0].position = item.source;
    scene.receivers[0].position = item.receiver;
    const paths = simulate(scene).pairs[0].reflections;
    assert.equal(paths.some((path) => path.order === 1 && path.boundaries[0] === item.boundary), item.included, item.name);
    [scene.sources[0].position, scene.receivers[0].position] = [item.receiver, item.source];
    const reverse = simulate(scene).pairs[0].reflections;
    assert.equal(reverse.some((path) => path.order === 1 && path.boundaries[0] === item.boundary), item.included, item.name + " reversed");
  }
});

test("corner and collapsed double reflections are not duplicated", () => {
  const scene = structuredClone(fixture.scene);
  scene.sources[0].position.y = 2;
  scene.receivers[0].position.y = 4;
  const paths = simulate(scene).pairs[0].reflections;
  assert.ok(!paths.some((path) => path.boundaries.join("/") === "left/front" || path.boundaries.join("/") === "front/left"));
  assert.ok(!paths.some((path) => path.order === 2 && path.boundaries[0] === path.boundaries[1]));
});

test("simulation results conform to the analytical output contract", () => {
  const shape = JSON.parse(readFileSync(new URL("./simulation.schema.json", import.meta.url)));
  const validate = new Ajv().compile(shape);
  const model = simulate(fixture.scene);
  assert.equal(validate(model), true, JSON.stringify(validate.errors));
  const lossless = structuredClone(fixture.scene);
  for (const coefficients of Object.values(lossless.room.boundaries)) coefficients[0] = 0;
  assert.equal(validate(simulate(lossless)), true, JSON.stringify(validate.errors));
  const invalid = structuredClone(model);
  invalid.pairs[0].reflections.find(({ order }) => order === 2).points.pop();
  assert.equal(validate(invalid), false);
  const aliased = structuredClone(model);
  aliased.pairs[0].direct.boundary = "back";
  assert.equal(validate(aliased), false);
});

test("decay estimates recover a known exponential and reject invalid ranges", () => {
  const pair = { direct: {delay: 0, bands: Array(6).fill(0)}, reflections: [], late: Array.from({length: 6}, () => ({start: 0, rt60: 2, energy: 1})) };
  const curve = sampleDecay(pair, null, [0, 0.5, 1, 2]);
  for (const [actual, expected] of curve.map((v, i) => [v, [0, -15, -30, -60][i]])) near(actual, expected);
  for (const band of [null, 0, 5]) {
    const metrics = estimateDecay(pair, band);
    for (const value of [metrics.edt, metrics.t20, metrics.t30]) near(value, 2);
  }
  pair.late[0].rt60 = null;
  assert.equal(estimateDecay(pair, null).edt, null);
  assert.equal(estimateDecay(pair, 0).t20, null);
  assert.notEqual(estimateDecay(pair, 1).t30, null);
  const impulse = {direct:{delay:0, bands:Array(6).fill(1)}, reflections:[], late:Array.from({length:6},()=>({start:0,rt60:1,energy:0}))};
  assert.equal(estimateDecay(impulse, null).edt, null);
});

test("coverage rows sample cell centres with direct level and room metrics", () => {
  const scene = structuredClone(fixture.scene);
  const grid = {height: 1.5, columns: 2, rows: 2};
  const cells = coverageRow(scene, "s", grid, 0);
  assert.equal(cells.length, 2);
  assert.deepEqual(cells.map(({x,y}) => ({x,y})), [{x:2.5,y:2},{x:7.5,y:2}]);
  for (const cell of cells) {
    const distance = math.norm([cell.x-2,cell.y-4,0]);
    near(cell.relativeDirectLevel, 10 * math.log10(1 / distance ** 2));
    const input = structuredClone(scene);
    input.receivers = [{id:"coverage",position:{x:cell.x,y:cell.y,z:grid.height},heading:0}];
    const expected = simulate(input).pairs[0];
    near(cell.directToReverberant, expected.directToReverberant);
    near(cell.clarity50, expected.clarity50);
  }
  scene.sources[0].power = 4;
  near(coverageRow(scene, "s", grid, 0)[0].relativeDirectLevel - cells[0].relativeDirectLevel, 10 * math.log10(4));
  scene.sources[0].position = {x:5,y:4,z:1.5};
  assert.deepEqual(coverageRow(scene, "s", {height:1.5,columns:1,rows:1},0)[0], {x:5,y:4,relativeDirectLevel:null,directToReverberant:null,clarity50:null});
  assert.throws(() => coverageRow(scene, "missing", grid, 0));
  assert.throws(() => coverageRow(scene, "s", {...grid,columns:33}, 0));
  assert.throws(() => coverageRow(scene, "s", grid, 2));
});

test("coverage requests and computed rows match the published schema", async () => {
  const { coverageRow } = await import("./engine.mjs");
  const ajv = new Ajv();
  ajv.addSchema(schema);
  const validate = ajv.compile(JSON.parse(readFileSync(new URL("./coverage.schema.json", import.meta.url))));
  const { scene } = fixture;
  const sourceId = scene.sources[0].id;
  const grid = { height: 1.5, columns: 4, rows: 4 };
  assert.equal(validate({ scene, sourceId, ...grid, row: 1 }), true);
  assert.equal(validate({ scene, sourceId, ...grid, columns: 33, row: 1 }), false);
  assert.equal(validate({ row: 1, ...grid, samples: coverageRow(scene, sourceId, grid, 1) }), true);
  assert.throws(() => coverageRow(scene, sourceId, grid, 4));
});

test("temperature changes propagation speed and Sabine decay consistently", () => {
  const scene = createDefaultScene();
  const baseline = simulate(scene);
  near(baseline.speedOfSound, 343);
  for (const temperature of [-20, 50]) {
    const changed = structuredClone(scene); changed.room.temperature = temperature;
    const actual = simulate(changed);
    const expected = 343 * math.sqrt((temperature + 273.15) / 293.15);
    near(actual.speedOfSound, expected);
    near(actual.pairs[0].direct.delay, actual.pairs[0].distance / expected);
    near(actual.bands[0].rt60, baseline.bands[0].rt60 * 343 / expected);
  }
  scene.room.temperature = 51;
  assert.ok(validateScene(scene).length);
});

test("centre time matches independently integrated octave and broadband energy", () => {
  const pair = simulate(fixture.scene).pairs[0];
  const weighted = pair.late.map((tail, band) => {
    const paths = [pair.direct, ...pair.reflections];
    const step = tail.rt60 / 4096;
    const samples = math.range(0.5, 8192, 1).toArray().map((i) => i * step);
    const density = samples.map((time) => math.pow(10, -6 * time / tail.rt60));
    const tailMean = math.dot(samples, density) / math.sum(density);
    const mass = math.sum(paths.map((path) => path.bands[band])) + tail.energy;
    const moment = math.sum(paths.map((path) => (path.delay - pair.direct.delay) * path.bands[band])) +
      tail.energy * (tail.start - pair.direct.delay + tailMean);
    assert.ok(Math.abs(pair.metricsByBand[band].centreTime - moment / mass) < 1e-6);
    return { moment, mass };
  });
  const expected = math.sum(weighted.map(({ moment }) => moment)) / math.sum(weighted.map(({ mass }) => mass));
  assert.ok(Math.abs(pair.centreTime - expected) < 1e-6);

  const scene = structuredClone(fixture.scene);
  for (const coefficients of Object.values(scene.room.boundaries)) coefficients.fill(1);
  assert.equal(simulate(scene).pairs[0].centreTime, 0);
  for (const coefficients of Object.values(scene.room.boundaries)) coefficients[0] = 0;
  const lossless = simulate(scene).pairs[0];
  assert.equal(lossless.centreTime, null);
  assert.equal(lossless.metricsByBand[0].centreTime, null);
  assert.equal(lossless.metricsByBand[1].centreTime, 0);
});

test("Eyring RT60 tracks mean absorption and approaches zero for a fully absorbing room", () => {
  const scene = structuredClone(fixture.scene);
  const absorbed = (coefficient) => {
    for (const coefficients of Object.values(scene.room.boundaries)) coefficients.fill(coefficient);
    return simulate(scene).bands[0];
  };
  const lightlyAbsorbed = absorbed(0.001);
  assert.ok(Math.abs(lightlyAbsorbed.eyringRt60 / lightlyAbsorbed.rt60 - 1) < 0.001);
  const band = absorbed(0.65);
  near(band.eyringRt60, band.rt60 * 0.65 / -math.log(1 - 0.65));
  assert.ok(band.eyringRt60 < band.rt60);
  assert.equal(absorbed(0).eyringRt60, null);
  assert.equal(absorbed(1).eyringRt60, 0);
});
