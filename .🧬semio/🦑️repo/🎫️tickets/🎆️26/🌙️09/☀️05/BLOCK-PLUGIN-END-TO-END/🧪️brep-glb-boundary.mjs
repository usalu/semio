import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
const read = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const fixture = read("🧫️brep-glb-boundary.json");
assert.ok(new Ajv().validate(read("🧬️brep-glb-boundary.schema.json"), fixture));
for (const row of fixture.cases) {
  const b = Buffer.from(row.hex, "hex");
  const accepted = b.length >= 12 && b.length <= fixture.maximumInput && b.subarray(0,4).toString("ascii") === "glTF" && b.readUInt32LE(4) === 2 && b.readUInt32LE(8) === b.length;
  assert.equal(accepted,row.accepted,row.name);
  if (accepted && !row.cancel) assert.equal(b.toString("base64"),row.base64);
  if (row.cancel) assert.equal(row.base64,undefined);
}
assert.ok(fixture.urlPrefix.length + Math.ceil(fixture.maximumInput / 3) * 4 < 1_000_000);
console.log("Ajv and Node base64: bounded header acceptance, refusal, cancellation and carrier size passed");
