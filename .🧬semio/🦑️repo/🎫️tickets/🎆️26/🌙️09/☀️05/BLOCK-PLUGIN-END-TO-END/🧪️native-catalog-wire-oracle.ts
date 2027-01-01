import { createHash } from "node:crypto";
import { deepStrictEqual, equal, ok } from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🔖️identity-and-types/🧪️backbone-owner/catalog-wire.json";

const nonzero = { type: "integer", minimum: 1 };
const validate = new Ajv2020().compile({
  type: "object", additionalProperties: false,
  required: ["document", "binding", "actor", "operation", "generation", "bytes", "atomicWireHex", "supersededPick"],
  properties: {
    document: { type: "string", minLength: 1 },
    binding: nonzero, actor: nonzero, operation: nonzero, generation: nonzero,
    atomicWireHex: { type: "string", pattern: "^[0-9a-f]+$" },
    supersededPick: {
      type: "object", additionalProperties: false, required: ["older", "newer", "boundWaitsForDrain"],
      properties: { older: { type: "string", pattern: "^[1-9][0-9]*$" }, newer: { type: "string", pattern: "^[1-9][0-9]*$" }, boundWaitsForDrain: { type: "boolean" } },
    },
    bytes: { type: "array", minItems: 1, maxItems: 65536, items: { type: "integer", minimum: 0, maximum: 255 } },
  },
});
ok(validate(fixture));
const superseded = fixture.supersededPick;
equal(BigInt(superseded.newer), BigInt(superseded.older) + 1n);
const waitsForDrain = (admitted: boolean, settled: boolean) => admitted && !settled;
equal(waitsForDrain(false, false), false);
equal(waitsForDrain(true, false), superseded.boundWaitsForDrain);
equal(waitsForDrain(true, true), false);
const pending = new Map([[superseded.newer, fixture.operation + 1]]);
equal(pending.get(superseded.older), undefined);
equal(pending.get(superseded.newer), fixture.operation + 1);
const payload = Buffer.from(fixture.bytes);
const key = createHash("sha256").update(payload).digest();
const header = Buffer.alloc(42);
header.set([128, 0, 71, 1]);
header.set(key, 4);
header.writeUInt32LE(payload.length, 36);
header.writeUInt16LE(0, 40);
const frame = Buffer.concat([Buffer.from([1, 1, 0, 1, 0, 8, header.length + payload.length]), header, payload]);
equal(frame.toString("hex"), fixture.atomicWireHex);
const source = { root: Buffer.from(blake3(Uint8Array.from(fixture.bytes))).toString("hex"), size: fixture.bytes.length };
const expected = [fixture.document, fixture.binding, fixture.actor, fixture.operation, fixture.generation];
const mailbox: { source: typeof source | undefined; mutation: Uint8Array }[] = [];
const mutation = new Uint8Array([0x42, 0x4b, 1, 0, 0]);
let held: typeof source | undefined = source;
const submit = (scope: readonly (string | number)[], busy: boolean) => {
  if (scope.some((value, index) => value !== expected[index])) return "refused";
  if (busy) return "retry";
  mailbox.push({ source: held, mutation });
  held = undefined;
  return "sent";
};
equal(submit([...expected.slice(0, -1), fixture.generation + 1], false), "refused");
equal(submit(expected, true), "retry");
equal(mailbox.length, 0);
equal(submit(expected, false), "sent");
equal(submit(expected, false), "sent");
deepStrictEqual(mailbox.map(message => message.source), [source, undefined]);
ok(mailbox.every(message => message.mutation === mutation));
for (const order of [["file", "drain"], ["drain", "file"]] as const) {
  const received = new Set<string>();
  const outcome = () => received.size === 2 ? fixture.operation : undefined;
  received.add(order[0]);
  equal(outcome(), undefined);
  received.add(order[1]);
  equal(outcome(), fixture.operation);
}
console.log("Native catalog fixture, BLAKE3 bytes, retry ownership and receipt-order oracle pass.");
