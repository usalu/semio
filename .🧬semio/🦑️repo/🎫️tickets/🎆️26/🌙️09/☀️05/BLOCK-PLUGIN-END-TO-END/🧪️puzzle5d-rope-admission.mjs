import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Validator } from "jsonschema";

const read = (file, base = import.meta.url) => JSON.parse(readFileSync(new URL(file, base), "utf8"));
const repository = new URL("../../../../../../../", import.meta.url);
const fixture = read("./🧪️puzzle5d-rope-admission.json");
const fixtureSchema = read("./🔣️puzzle5d-rope-admission.json");
const block = read("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🔣️.json", repository);
const puzzle = read("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️schema/🔣️.json", repository);
const producer = block.properties.gripKinds.items.properties.defaultRopeKind;
const consumer = puzzle.properties.grips.items.properties.defaultRopeKind;
const validator = new Validator();
assert.ok(validator.validate(fixture, fixtureSchema).valid);
assert.equal(consumer.maxLength, fixture.maxCodepoints);
assert.equal(producer.maxLength, consumer.maxLength);

function resolve(id, rows, authored = true) {
  if (authored && (Buffer.byteLength(id, "utf8") > fixture.maxUtf8Bytes || [...id].length > consumer.maxLength || rows.length > fixture.maxRopeKinds)) return "limit";
  if (id === "") return "accepted";
  const count = rows.filter(row => row === id).length;
  return count === 0 ? "unresolved" : count === 1 ? "accepted" : "ambiguous";
}

for (const row of fixture.cases) {
  assert.equal(resolve(row.reference, row.destination), row.outcome, row.id);
  assert.equal(validator.validate(row.reference, consumer).valid, [...row.reference].length <= consumer.maxLength, row.id);
  assert.equal(validator.validate(row.reference, producer).valid, [...row.reference].length <= producer.maxLength, row.id);
}
for (const row of fixture.closureCases) {
  assert.equal(resolve(row.ropeId, [row.ropeId]), "accepted", row.id);
  assert.equal(resolve(row.fastenerId, row.destinationFasteners, false), row.outcome, row.id);
}

const { references, destination, published } = fixture.lateFailure;
const referenceResults = references.map(id => resolve(id, destination));
assert.equal(referenceResults.every(result => result === "accepted") ? references.length : 0, published);
console.log(`Actual Block and Puzzle wire schemas validated with producer limit ${producer.maxLength} and consumer limit ${consumer.maxLength}. Neutral reference results matched the independent exact-ID oracle.`);

const mountedFixture = read("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json", repository);
const geometry = structuredClone(mountedFixture.wire);
geometry.gripKinds[0].defaultRopeKind = "rope-a";
assert.ok(validator.validate(geometry, block).valid, "actual mounted geometry wire with authored rope");
assert.equal(geometry.gripKinds[0].defaultRopeKind, "rope-a");
assert.equal(resolve(geometry.gripKinds[0].defaultRopeKind, ["rope-a"]), "accepted");
assert.equal(resolve(geometry.gripKinds[0].defaultRopeKind, []), "unresolved");
assert.equal(resolve(geometry.gripKinds[0].defaultRopeKind, ["rope-a", "rope-a"]), "ambiguous");
console.log("Mounted Block geometry fixture validates with an authored rope and exact authority vectors");
