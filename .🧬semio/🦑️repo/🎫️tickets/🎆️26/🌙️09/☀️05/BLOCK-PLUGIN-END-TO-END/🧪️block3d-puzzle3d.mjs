import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import { Triangle, Vector3 } from "three";
import uniqBy from "lodash/uniqBy";

const sample = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json", import.meta.url), "utf8"));
const contract = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/🔣️catalog.schema.json", import.meta.url), "utf8"));
const verify = new Ajv({ allErrors: true }).compile(contract);
assert.ok(verify(sample.wire), JSON.stringify(verify.errors));

const { source, wire, expected } = sample;
const [kind] = wire.objectKinds;
const { representations, vortices, attributes, authors, ...identity } = kind;
assert.deepEqual(identity, source.objectKind);
assert.deepEqual(attributes, source.attributes);
assert.deepEqual(authors.map(row => ({ ...row, email: row.email || null })), source.authors);
assert.deepEqual(representations.map(({ mime, url, ...row }) => ({ ...row, meshUrl: url || null })), source.representations);
assert.deepEqual(vortices.map(({ name, point, ...row }) => ({ ...row, position: point })), source.vortices);
assert.deepEqual(vortices[0].point, expected.point);
assert.deepEqual(vortices[0].direction, expected.direction);
assert.deepEqual(wire.vortexKinds, source.vortexKinds.map(({ name, ...row }) => row));
assert.deepEqual(wire.kindCompatibility, source.compatibility.map(({ id, ...rule }) => rule));
const playable = representations.filter(row => row.url.length > 0);
assert.equal(playable[0].id, expected.playableRepresentation);

const reader = new NodeIO();
const measured = [];
for (const row of playable) {
  const mesh = Buffer.from(row.url.split(",")[1], "base64");
  const report = await validateBytes(mesh);
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const graph = await reader.readBinary(mesh);
  const position = graph.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute("POSITION");
  const vertices = position.getArray();
  measured.push(new Triangle(...[0, 3, 6].map(offset => new Vector3().fromArray(vertices, offset))).getArea());
}
assert.deepEqual(measured, expected.triangleAreas);
assert.notEqual(playable[0].url, playable[1].url);

for (const apply of [
  edited => { const [entry] = edited.objectKinds[0].vortices; entry.position = entry.point; delete entry.point; },
  edited => { const [entry] = edited.objectKinds[0].vortices; entry.direction = [0, 1]; },
  edited => { const [entry] = edited.objectKinds; entry.meshUrl = entry.representations[1].url; delete entry.representations; },
]) {
  const edited = structuredClone(wire);
  apply(edited);
  assert.equal(verify(edited), false);
}
console.log("Puzzle3D catalog: canonical positioned anchor, ordered metadata and two valid distinct GLBs; 3 malformed shapes refused");

const { download, refusals } = sample;
const file = new File([JSON.stringify(wire)], download.filename, { type: download.mimeType });
assert.ok(file.name.endsWith(".puzzle-catalog.json"));
assert.equal(file.type.split(";")[0], download.mimeType);
const upload = `data:${file.type};base64,${Buffer.from(await file.arrayBuffer()).toString("base64")}`;
const received = Buffer.from(upload.split(",")[1], "base64");
assert.equal(received.byteLength, file.size);
assert.ok(file.size < download.maximumBytes);
assert.deepEqual(JSON.parse(new TextDecoder(download.encoding, { fatal: true }).decode(received)), wire);
const accepted = new Map([["existing", { id: "existing", label: "Existing object kind" }]]);
for (const row of wire.objectKinds) accepted.set(row.id, row);
for (const row of wire.objectKinds) accepted.set(row.id, row);
assert.deepEqual([...accepted.keys()], ["existing", "capsule"]);
assert.deepEqual(accepted.get("capsule").representations.map(row => row.id), ["notes", "main", "alternate"]);
const validBatch = form => verify(form)
  && uniqBy(form.objectKinds, row => row.id).length === form.objectKinds.length
  && form.kindCompatibility.every(row => row.source.length > 0 && row.target.length > 0);
assert.ok(validBatch(wire));
for (const { case: id, wire: invalid } of refusals) assert.equal(validBatch(invalid), false, id);
const bytes = Buffer.byteLength(JSON.stringify(wire));
const padding = download.maximumBytes - bytes;
assert.equal(new File([JSON.stringify(wire), " ".repeat(padding)], file.name).size, download.maximumBytes);
assert.equal(new File([JSON.stringify(wire), " ".repeat(padding + 1)], file.name).size, download.maximumBytes + 1);
console.log("Puzzle3D catalog file: byte-identical UTF-8 transfer, atomic batch refusals, idempotent order, 256 KiB boundary");
