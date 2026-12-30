/** 🧪️ Prospective original-source page lifecycle; no production protocol is exercised. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("./🧫️outbound-archive-pages.schema.json", import.meta.url)));
const fixture = JSON.parse(readFileSync(new URL("./🧫️outbound-archive-pages.json", import.meta.url)));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const u64 = value => /^(0|[1-9][0-9]*)$/u.test(value) && BigInt(value) <= 0xffff_ffff_ffff_ffffn;
assert.ok(u64("18446744073709551615"));
assert.ok(!u64("18446744073709551616") && !u64("01"));
const numeric = ["instance", "activation", "lifetime", "operation", "generation", "children", "incarnation"];
for (const scenario of fixture.cases) {
  let state = "live", frontier = 0, index = 0, offered = null, lastAck = null, owned = false;
  const total = fixture.pages.reduce((sum, hex) => sum + hex.length / 2, 0);
  for (const step of scenario.steps) {
    const who = { ...fixture.owner, ...step.who };
    assert.ok(numeric.every(key => u64(who[key])), `${scenario.name}: invalid u64`);
    let result, bytes;
    if (["instance", "activation", "lifetime", "operation", "source"].some(key => who[key] !== fixture.owner[key])) result = "foreign";
    else if (!["abort", "retire"].includes(step.action) && state === "stale") result = "stale";
    else if (state === "live" && !["abort", "retire"].includes(step.action) && ["revision", "generation", "children", "incarnation"].some(key => who[key] !== fixture.owner[key])) { if (step.grant === false) result = "pending"; else { state = "stale"; result = "stale"; } }
    else if (step.action === "retire" && !["finished", "aborting"].includes(state)) result = "unavailable";
    else if (step.action !== "retire" && state !== "live" && !(step.action === "abort" && state === "stale")) result = "unavailable";
    else if (step.action === "offer" && (index >= fixture.pages.length || step.offset !== frontier)) result = "wrong-range";
    else if (step.action === "ack" && !(offered && step.offset === frontier && step.length === offered.length / 2) && !(lastAck && step.offset === lastAck.offset && step.length === lastAck.length)) result = "wrong-range";
    else if (step.action === "finish" && (frontier !== total || offered !== null)) result = "wrong-range";
    else if (step.grant === false) result = "pending";
    else if (step.action === "retire" && step.retirement !== "closed") result = "pending";
    else if (step.action === "offer") { bytes = fixture.pages[index]; result = offered === null ? "offered" : "replay"; offered = bytes; }
    else if (step.action === "ack" && lastAck && step.offset === lastAck.offset && step.length === lastAck.length) result = "ack-replay";
    else if (step.action === "ack") { lastAck = { offset: frontier, length: offered.length / 2 }; frontier += offered.length / 2; index++; offered = null; result = "acknowledged"; }
    else if (step.action === "finish") { state = "finished"; owned = true; result = "complete"; }
    else if (step.action === "abort") { state = "aborting"; result = "aborting"; }
    else { state = "retired"; result = "retired"; }
    const actual = { result, state, frontier, owned, durable: "unknown", ...(bytes === undefined ? {} : { bytes }) };
    assert.deepEqual(actual, step.expect, `${scenario.name}: ${step.action}`);
  }
}
const b = fixture.boundary;
assert.equal(Math.ceil(b.totalBytes / b.pageBytes), b.expectedPages);
assert.equal(b.totalBytes - (b.expectedPages - 1) * b.pageBytes, b.lastBytes);
console.log(`schema, ${fixture.cases.length} lifecycle traces and large boundary passed`);
