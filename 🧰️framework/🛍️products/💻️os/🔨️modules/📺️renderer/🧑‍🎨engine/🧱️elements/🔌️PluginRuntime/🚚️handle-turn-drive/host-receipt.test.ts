import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { encodeHostReceipt, encodeHostReceiptAck, decodeHostReceiptAck, type HostReceipt } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { hostReceiptMatchesV1 } from "./host-receipt.ts";
import fixture from "./host-receipt-cases.json";

const receipt = { ...fixture.receipt, operation: BigInt(fixture.receipt.operation), generation: BigInt(fixture.receipt.generation), outcome: "ready" as const };

describe("host receipt matching", () => {
  it("matches all fields and rejects malformed and different outcomes", () => {
    const request = encodeHostReceipt(receipt), oracle = new Ajv().compile(fixture.schema);
    const check = (candidate: HostReceipt) => { const decoded = decodeHostReceiptAck(encodeHostReceiptAck(candidate))!; const value = { ...decoded, operation: String(decoded.operation), generation: String(decoded.generation) }; expect(hostReceiptMatchesV1(request, encodeHostReceiptAck(candidate))).toBe(oracle(value)); };
    check(receipt);
    expect(hostReceiptMatchesV1(request, encodeHostReceiptAck(receipt))).toBe(true);
    expect(hostReceiptMatchesV1(request, request)).toBe(false);
    expect(hostReceiptMatchesV1(request, new Uint8Array())).toBe(false);
    for (const [field, value] of Object.entries(fixture.mismatches)) {
      const changed = { ...receipt, [field]: field === "operation" || field === "generation" ? BigInt(value as string) : value };
      check(changed as HostReceipt);
      expect(hostReceiptMatchesV1(request, encodeHostReceiptAck(changed as HostReceipt))).toBe(false);
    }
  });
});
