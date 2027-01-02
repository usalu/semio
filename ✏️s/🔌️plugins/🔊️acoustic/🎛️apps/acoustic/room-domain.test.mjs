import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { createDefaultScene } from "./engine.mjs";
import { applyRoomEvent, changeBetweenScenes, decideRoomEdit, newPointPosition } from "./room-domain.mjs";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const read = (file) => JSON.parse(readFileSync(new URL("../../🔨️modules/🧮️simulation/📦️packages/🦀️rust/" + file, import.meta.url)));
const sceneSchema = JSON.parse(readFileSync(new URL("./scene.schema.json", import.meta.url)));
const validate = new Ajv().addSchema(sceneSchema).compile(read("journal.schema.json"));

test("room commands and replay match the cross-language fixture and independent schema", () => {
  const { initialRevision, initialScene, steps, expected } = read("journal.fixture.json");
  let state = { revision: initialRevision, scene: initialScene };
  for (const { command, event } of steps) {
    assert.equal(validate(command), true);
    assert.equal(validate({ state, command }), true);
    assert.deepEqual(decideRoomEdit(state, command), event);
    assert.equal(validate(event), true);
    const next = applyRoomEvent(state, event);
    assert.equal(validate({ state: next, event }), true);
    assert.deepEqual(changeBetweenScenes(state.scene, next.scene), command.change);
    assert.equal(decideRoomEdit(next, command), null);
    state = next;
  }
  assert.equal(state.revision, expected.revision);
  assert.equal(state.scene.sources.length, expected.sourceCount);
  assert.equal(state.scene.room.temperature, expected.temperature);
  assert.deepEqual(state.scene.receivers[0].position, expected.receiverPosition);
  assert.equal(state.scene.receivers[0].heading, expected.receiverHeading);
});

test("room edits cannot replay at a wrong revision or leave invalid geometry", () => {
  const state = { revision: 0, scene: createDefaultScene() };
  const change = { type: "setDimensions", width: 5, depth: 8, height: 3 };
  assert.equal(decideRoomEdit(state, { expectedRevision: 0, change }), null);
  assert.equal(applyRoomEvent(state, { revision: 1, change }), null);
  assert.equal(applyRoomEvent(state, { revision: 2, change: { ...change, width: 15 } }), null);
  assert.equal(applyRoomEvent(state, { revision: 1, change: { type: "removeSource", id: "missing" } }), null);
  assert.equal(applyRoomEvent(state, { revision: 1, change: { type: "setAbsorption", boundary: "__proto__", coefficients: [0, 0, 0, 0, 0, 0] } }), null);
  assert.deepEqual(state.scene, createDefaultScene());
});

test("temperature is a validated revision-checked room edit", () => {
  const state = {revision:0,scene:createDefaultScene()};
  const command = {expectedRevision:0,change:{type:"setTemperature",temperature:30}};
  const event = decideRoomEdit(state,command);
  assert.deepEqual(event,{revision:1,change:command.change});
  const next = applyRoomEvent(state,event);
  assert.equal(next.scene.room.temperature,30);
  assert.deepEqual(changeBetweenScenes(state.scene,next.scene),command.change);
  assert.equal(decideRoomEdit(state,{expectedRevision:0,change:{type:"setTemperature",temperature:51}}),null);
});

test("snapshot replacement validates its scene and advances only on a matching revision", () => {
  const state = {revision:0,scene:createDefaultScene()};
  const scene = createDefaultScene(); scene.room.temperature = 35; scene.room.width = 12;
  const command = {expectedRevision:0,change:{type:"replaceScene",scene}};
  assert.equal(validate(command),true);
  const event = decideRoomEdit(state,command);
  assert.deepEqual(applyRoomEvent(state,event),{revision:1,scene});
  assert.equal(decideRoomEdit(state,{...command,expectedRevision:1}),null);
  const invalid = structuredClone(scene); invalid.room.temperature = 100;
  assert.equal(decideRoomEdit(state,{expectedRevision:0,change:{type:"replaceScene",scene:invalid}}),null);
  assert.deepEqual(state.scene,createDefaultScene());
});

test("listener heading is validated, independently addressed and revision checked", () => {
  const scene = createDefaultScene();
  scene.receivers.push({ id: "receiver-2", position: { x: 7, y: 3, z: 1.5 }, heading: 0 });
  const state = { revision: 3, scene };
  const propose = (heading, id = "receiver-2") => ({ expectedRevision: 3, change: { type: "setReceiverHeading", id, heading } });
  for (const heading of [-180, 90, 180]) {
    const command = propose(heading);
    assert.equal(validate(command), true);
    const next = applyRoomEvent(state, decideRoomEdit(state, command));
    assert.deepEqual(next.scene.receivers.map(({ heading }) => heading), [0, heading]);
    assert.deepEqual(changeBetweenScenes(state.scene, next.scene), command.change);
    assert.equal(decideRoomEdit(next, command), null);
  }
  for (const heading of [-181, 181, "90"]) {
    assert.equal(validate(propose(heading)), false);
    assert.equal(decideRoomEdit(state, propose(heading)), null);
  }
  assert.equal(decideRoomEdit(state, propose(90, "missing")), null);
});


test("new points avoid both collections and fall back to another row", () => {
  const fixture = JSON.parse(readFileSync(new URL("./point-placement.fixture.json", import.meta.url)));
  const scene = createDefaultScene();
  Object.assign(scene.room, { width: fixture.width, depth: fixture.depth, height: fixture.height });
  scene.sources = fixture.sources.map((position, index) => ({ ...scene.sources[0], id: "source-" + index, position }));
  scene.receivers = fixture.receivers.map((position, index) => ({ ...scene.receivers[0], id: "listener-" + index, position }));
  const validateScene = new Ajv().compile(sceneSchema);
  assert.equal(validateScene(scene), true);
  assert.equal(scene.sources[0].position.z, 1);
  assert.deepEqual(newPointPosition(scene), fixture.expected);
  assert.equal(validateScene({ ...scene, sources: [...scene.sources, { ...scene.sources[0], id: "source-new", position: fixture.expected }] }), true);
  assert.ok([...scene.sources, ...scene.receivers].every(({ position }) => position.x !== fixture.expected.x || position.y !== fixture.expected.y));
});
