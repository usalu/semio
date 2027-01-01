import test from "node:test";
import assert from "node:assert/strict";
import { isUtf8 } from "node:buffer";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { createDefaultScene } from "./engine.mjs";
import { createProject, decodeProject, decodeProjectFile, encodeProject } from "./project.mjs";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const readSchema = (name) => JSON.parse(readFileSync(new URL(name, import.meta.url)));
const validate = new Ajv().addSchema(readSchema("./scene.schema.json")).compile(readSchema("./project.schema.json"));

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

test("portable point identifiers accept only Unicode scalar values", () => {
  const cases = readSchema("./point-id.fixture.json");
  for (const { jsonStringBody, repeat, valid } of cases) {
    const id = JSON.parse('"' + jsonStringBody.repeat(repeat) + '"');
    for (const key of ["sources", "receivers"]) {
      const file = encodeProject(createProject());
      file.project.scene[key][0].id = id;
      assert.equal(validate(file), valid, JSON.stringify({ id: jsonStringBody, repeat, key }));
      if (valid) assert.equal(decodeProject(file).scene[key][0].id, id);
      else {
        assert.throws(() => decodeProject(file), /Invalid Acoustic project/);
        assert.throws(() => encodeProject(file.project), /Invalid Acoustic project/);
      }
    }
  }
});

test("portable file decoding agrees with a separate JSON parser on decoded duplicate names", () => {
  const { parseTree } = require("jsonc-parser");
  const fixture = readSchema("./scene.fixture.json");
  const original = JSON.stringify(fixture.scene);
  const bytes = new TextEncoder();
  function hasDuplicate(node) {
    const children = node.children ?? [];
    if (node.type === "object" && new Set(children.map(property => property.children[0].value)).size !== children.length) return true;
    return children.some(hasDuplicate);
  }
  for (const { name, marker, replacement, valid } of readSchema("./portable-json-input.fixture.json")) {
    assert.ok(original.includes(marker), name);
    const text = original.replace(marker, () => replacement);
    const tree = parseTree(text.replace(/^\uFEFF/, ""));
    assert.ok(tree, name);
    assert.equal(!hasDuplicate(tree), valid, name);
    if (valid) assert.deepEqual(decodeProjectFile(bytes.encode(text)).scene, JSON.parse(text.replace(/^\uFEFF/, "")), name);
    else assert.throws(() => decodeProjectFile(bytes.encode(text)), /Duplicate JSON member/, name);
  }
});

test("portable file decoding rejects malformed UTF-8 before interpreting identifiers", () => {
  const original = JSON.stringify(readSchema("./scene.fixture.json").scene).replace('"s"', '"!"');
  const bytes = new TextEncoder().encode(original);
  const marker = bytes.indexOf(33);
  assert.ok(marker > 0);
  bytes[marker] = 255;
  assert.equal(isUtf8(bytes), false);
  assert.throws(() => decodeProjectFile(bytes), TypeError);
});

test("portable file byte limits match the native room carrier", () => {
  const state = createProject();
  const project = encodeProject(state);
  const bytes = new TextEncoder();
  const text = JSON.stringify(project);
  for (const { name, bytes: extent, valid } of readSchema("./portable-file-size.fixture.json")) {
    const file = bytes.encode(text.padEnd(extent, " "));
    assert.equal(file.byteLength, extent, name);
    assert.equal(validate(JSON.parse(new TextDecoder().decode(file))), true, name);
    if (valid) assert.deepEqual(decodeProjectFile(file), state, name);
    else assert.throws(() => decodeProjectFile(file), RangeError, name);
  }
});

test("the native carrier scenario remains valid at the largest pair set and can be interrupted", () => {
  const { visit } = require("jsonc-parser");
  const law = readSchema("./portable-carrier-control.fixture.json");
  const state = createProject();
  for (const [collection, scalar] of [["sources", "😀"], ["receivers", "🎧"]]) {
    const points = state.scene[collection];
    for (let index = 1; index < law.maximumPoints; index++) {
      points.push({ ...structuredClone(points[0]), id: index + scalar.repeat(law.maximumIdentifierScalars - 1) });
    }
  }
  const project = encodeProject(state);
  assert.equal(validate(project), true, JSON.stringify(validate.errors));
  assert.deepEqual(decodeProjectFile(new TextEncoder().encode(JSON.stringify(project))), state);

  const text = JSON.stringify(createDefaultScene()) + " ".repeat(law.trailingSpaces);
  const stop = new Error("cancel carrier");
  let offset = 0;
  assert.throws(() => visit(text, {
    onObjectProperty(_property, start, length) {
      offset = start + length;
      if (offset >= law.abortAfterBytes) throw stop;
    },
  }), error => error === stop);
  assert.ok(offset >= law.abortAfterBytes && offset < law.trailingSpaces);
});
