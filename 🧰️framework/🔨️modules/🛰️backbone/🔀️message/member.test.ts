import { expect, test } from "bun:test";
import cases from "./member.cases.json" with { type: "json" };
import { documentBackboneEffectV1 } from "../🔗️binding/🟦️.ts";
import { decodeBackboneMessage, encodeBackboneMessage, parseInboundDocumentBackboneMessage } from "./🟦️.ts";

for (const row of cases.cases) {
  test(`canonical Rust member ${row.owner}/${row.slot}/${row.childId}`, () => {
    const expected = Uint8Array.from(Buffer.from(row.hex, "hex"));
    const message = { kind: "member" as const, owner: row.owner, slot: row.slot, childId: row.childId, envelopes: Uint8Array.from(row.envelopes) };
    expect(encodeBackboneMessage(message)).toEqual(expected);
    expect(decodeBackboneMessage(expected)).toEqual(message);
    expect(() => decodeBackboneMessage(Uint8Array.from([...expected, 0]))).toThrow();
    expect(() => parseInboundDocumentBackboneMessage(expected)).toThrow();
    expect(() => documentBackboneEffectV1(expected)).toThrow("actor-document-port.member-lane-unavailable");
  });
}

test("other backbone variants preserve their canonical round trip", () => {
  const messages = [
    { kind: "genesis" as const, pack: Uint8Array.of(0, 255) },
    { kind: "mutations" as const, envelopes: Uint8Array.of(5, 0, 7) },
    { kind: "ack" as const, opIds: ["a", "a", "β"] },
    { kind: "retract" as const, mutationIds: ["m-1"] },
  ];
  for (const message of messages) expect(decodeBackboneMessage(encodeBackboneMessage(message))).toEqual(message);
});
