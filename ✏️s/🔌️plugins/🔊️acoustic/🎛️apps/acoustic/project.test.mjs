import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { createDefaultScene } from "./engine.mjs";
import { createProject, decodeProject, encodeProject } from "./project.mjs";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const readSchema = (name) => JSON.parse(readFileSync(new URL(name, import.meta.url)));
const validate = new Ajv().addSchema(readSchema("./scene.schema.json"), "scene.schema.json").compile(readSchema("./project.schema.json"));

test("portable projects round-trip through the independently validated file contract", () => {
  const state = { ...createProject(), signal: "speech", mode: "direct", volume: 0.6, showPaths: false };
  state.scene.receivers[0].heading=-45;
  state.scene.receivers.push({...structuredClone(state.scene.receivers[0]),id:"other",heading:90});
  const expected = encodeProject(state);
  assert.deepEqual(encodeProject({ ...state, coverage: { height: 2, resolution: 32 }, credential: "local-only" }), expected);
  assert.equal(validate(expected), true, JSON.stringify(validate.errors));
  assert.deepEqual(decodeProject(JSON.parse(JSON.stringify(expected))), state);
  assert.deepEqual(decodeProject(createDefaultScene()), createProject());
});

test("project import rejects unrecognized keys, versions and unusable selections", () => {
  const data = encodeProject(createProject());
  const invalidVersion = { ...data, version: 2 };
  assert.equal(validate(invalidVersion), false);
  assert.throws(() => decodeProject(invalidVersion));
  assert.throws(() => decodeProject({ ...data, credentials: [] }));
  const invalidProject = { ...data, project: { ...data.project, extra: 0 } };
  assert.equal(validate(invalidProject), false);
  assert.throws(() => decodeProject(invalidProject));
  assert.throws(() => decodeProject({ ...data, project: { ...data.project, receiver: 1 } }));
  assert.throws(() => decodeProject({ ...data, project: { ...data.project, volume: -1 } }));
});
