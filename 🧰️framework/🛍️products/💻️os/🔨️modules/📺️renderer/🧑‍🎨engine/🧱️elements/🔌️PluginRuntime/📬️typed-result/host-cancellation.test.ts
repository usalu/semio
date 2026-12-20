import { afterEach, describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { TYPED_OPERATION_LANE_HOST_CANCEL } from "@semio-tech/framework/actor/wire-turn";
import { decodeHostCancel, encodeHostCancel } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { hostCancellationAdmissions, typedOperationAcknowledgements } from "./🟦️.ts";
import fixture from "../🚚️handle-turn-drive/host-receipt-cases.json";

const token = { ...fixture.receipt, operation: BigInt(fixture.receipt.operation), generation: BigInt(fixture.receipt.generation) };
function page(payload: Uint8Array) {
  const header = Buffer.alloc(30);
  header.writeUInt32LE(token.receiver, 0); header.writeBigUInt64LE(31n, 4); header.writeBigUInt64LE(5n, 12);
  header.writeUInt32LE(0, 20); header[24] = 1; header[25] = TYPED_OPERATION_LANE_HOST_CANCEL; header.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(token.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, payload])) } };
}
afterEach(() => hostCancellationAdmissions.delete(token.receiver));
describe("host cancellation page custody", () => {
  test("acknowledges only after exact owner admission", () => {
    const bytes = encodeHostCancel(token), turn = { effects: [page(bytes)] } as never;
    expect(typedOperationAcknowledgements(turn)).toHaveLength(0);
    hostCancellationAdmissions.set(token.receiver, () => false);
    expect(typedOperationAcknowledgements(turn)).toHaveLength(0);
    let admitted: unknown;
    hostCancellationAdmissions.set(token.receiver, payload => { admitted = decodeHostCancel(payload); return true; });
    expect(typedOperationAcknowledgements(turn)).toHaveLength(1);
    expect(admitted).toEqual({ receiver: token.receiver, operation: token.operation, generation: token.generation, sequence: token.sequence, attempt: token.attempt });
  });
});
