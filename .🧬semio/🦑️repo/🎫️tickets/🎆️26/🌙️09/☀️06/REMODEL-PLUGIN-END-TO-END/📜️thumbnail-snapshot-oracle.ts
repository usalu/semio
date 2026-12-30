/** 🖼️ Checks canonical thumbnail snapshots with Ajv and the TypeScript JSON codec. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import { Kind, parse as parseGraphQL } from "graphql";
import protobuf from "protobufjs";

const [root, fixturePath] = process.argv.slice(2);
const read = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const load = (path: string) => import(pathToFileURL(resolve(root, path)).href);
const [artifact, snapshot, fixture, model, io, dsl] = await Promise.all([
  read(resolve(root, "🧬️schema/🔣️.json")),
  read(resolve(root, "🧬️schema/📸️snapshot/🔣️.json")),
  read(resolve(fixturePath)),
  load("🧬️schema/📸️snapshot/🟦️.ts"),
  load("🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts"),
  load("🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🟦️.ts"),
]);
const ajv = new Ajv({ strict: false }).addFormat("uint32", { type: "number", validate: value => Number.isInteger(value) && value >= 0 && value <= 0xffffffff }).addSchema(artifact);
const validators = [ajv.getSchema(artifact.$id)!, ajv.compile(snapshot)];
const protocols = await Promise.all([
  ["🧬️schema", "semio.s.remodel.remodeling.artifact.RemodelingArtifact"],
  ["🧬️schema/📸️snapshot", "semio.s.remodel.remodeling.snapshot.RemodelingSnapshot"],
].map(async ([folder, qualified]) => {
  const [proto, graphql] = await Promise.all(["🛰️.proto", "🔗️.graphql"].map(name => readFile(resolve(root, folder, name), "utf8")));
  const declared = parseGraphQL(graphql).definitions.find(definition => definition.kind === Kind.OBJECT_TYPE_DEFINITION && definition.name.value === qualified.split(".").at(-1));
  assert.ok(declared?.kind === Kind.OBJECT_TYPE_DEFINITION && declared.fields?.some(field => field.name.value === "thumbnailBindings"));
  const type = protobuf.parse(proto).root.lookupType(qualified);
  assert.equal(type.fields.thumbnailBindings?.id, 13);
  return type;
}));
const base = JSON.parse(io.remodelingSnapshotToJsonText(model.defaultRemodelingSnapshot()));
for (const { name, entry, valid, validNative = valid, key = "6:sourcergba-box-png-v1" } of fixture.cases) {
  const json = entry ? { ...base, thumbnailBindings: { [key]: entry } } : base;
  const blob = entry?.blob;
  const storage = blob ? `blob { content-id="${blob.contentId}" mime="${blob.mime}" width=${blob.width} height=${blob.height} byte-length=${blob.byteLength} leaf-count=${blob.leafCount} }` : "";
  const failure = entry?.failure ? `failure="${entry.failure}"` : "";
  const text = `semio remodeling.remodeling.dsl v1\nschema="remodeling.scene" id="thumbnail-example"\n` +
    (entry ? `thumbnail-bindings={ "${key}" { source-content-id="${entry.sourceContentId}" recipe="${entry.recipe}" ${storage} ${failure} } }` : "");
  for (const validate of validators) assert.equal(validate(json), valid, `${name}: ${JSON.stringify(validate.errors)}`);
  if (!validNative) {
    assert.throws(() => io.decodeRemodelingSnapshot(json), model.RemodelingCodecError, name);
    assert.throws(() => dsl.remodelingSnapshotFromDslText(text), model.RemodelingCodecError, name);
    continue;
  }
  const decoded = io.decodeRemodelingSnapshot(json);
  const encoded = JSON.parse(io.remodelingSnapshotToJsonText(decoded));
  assert.deepEqual(encoded.thumbnailBindings, json.thumbnailBindings, name);
  assert.deepEqual(model.parseRemodelingSnapshot(decoded).thumbnailBindings, decoded.thumbnailBindings, name);
  assert.deepEqual(dsl.remodelingSnapshotFromDslText(text).thumbnailBindings, decoded.thumbnailBindings, name);
  if (entry) {
    for (const protocol of protocols) {
      const message = { thumbnailBindings: { [key]: entry } };
      assert.equal(protocol.verify(message), null);
      const roundtrip = protocol.toObject(protocol.decode(protocol.encode(message).finish())).thumbnailBindings[key];
      assert.deepEqual({ blob: null, failure: null, ...roundtrip }, entry, name);
    }
  }
}
console.log(`${fixture.cases.length} thumbnail snapshot cases`);

const [rows, delta, deltaIo, deltaProto, deltaGraphQL] = await Promise.all([
  read(resolve(root, "🧬️schema/🔺️diff/🧪️tests/🧫️thumbnail-rows/🔣️.json")),
  load("🧬️schema/🔺️diff/🟦️.ts"),
  load("🚪️io/📝️text/🔺️diff/🔣️json/🟦️.ts"),
  readFile(resolve(root, "🧬️schema/🔺️diff/🛰️.proto"), "utf8"),
  readFile(resolve(root, "🧬️schema/🔺️diff/🔗️.graphql"), "utf8"),
]);
assert.equal(protobuf.parse(deltaProto).root.lookupType("semio.s.remodel.remodeling.diff.RemodelingDiff").fields.thumbnailBindings?.id, 13);
assert.ok(parseGraphQL(deltaGraphQL).definitions.some(definition => definition.kind === Kind.OBJECT_TYPE_DEFINITION && definition.name.value === "RemodelingThumbnailBindingsDelta"));
assert.ok(!Object.hasOwn(deltaIo.encodeRemodelingDiff(delta.emptyRemodelingDiff()), "thumbnailBindings"));
const binding = { sourceContentId: "source-a", recipe: "rgba-box-png-v1", blob: null, failure: "failed" };
for (const { id, initial, operation, key, expected, refused } of rows.cases) {
  const document = model.defaultRemodelingSnapshot();
  document.thumbnailBindings = Object.fromEntries(initial.map((name: string) => [name, binding]));
  const row = operation === "insert" ? { row: operation, entity: { key, binding } } : { row: operation, key };
  const input = { thumbnailBindings: { rows: [row] } };
  const diff = deltaIo.decodeRemodelingDiff(input);
  assert.deepEqual(deltaIo.encodeRemodelingDiff(diff).thumbnailBindings, input.thumbnailBindings, id);
  if (refused) assert.throws(() => delta.applyRemodelingDiff(diff, document), delta.RemodelingDiffApplyError, id);
  else assert.deepEqual(Object.keys(delta.applyRemodelingDiff(diff, document).thumbnailBindings), expected, id);
  assert.deepEqual(Object.keys(document.thumbnailBindings), initial, id);
}
console.log(`${rows.cases.length} thumbnail row cases`);
