import { decodeHostReceipt, decodeHostReceiptAck } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";

/** 🤝️ Matches the complete canonical outcome and its guest acknowledgement. */
export function hostReceiptMatchesV1(request: Uint8Array, response: Uint8Array): boolean {
  const expected = decodeHostReceipt(request), actual = decodeHostReceiptAck(response);
  return expected !== null && actual !== null && expected.receiver === actual.receiver && expected.operation === actual.operation && expected.generation === actual.generation && expected.sequence === actual.sequence && expected.attempt === actual.attempt && expected.outcome === actual.outcome;
}

/** 🪪️ Names the complete originating operation effect. */
export function hostReceiptOwnerKeyV1(token: { readonly receiver: number; readonly operation: bigint; readonly generation: bigint; readonly sequence: number; readonly attempt: number }): string { return `${token.receiver}/${token.operation}/${token.generation}/${token.sequence}/${token.attempt}`; }
