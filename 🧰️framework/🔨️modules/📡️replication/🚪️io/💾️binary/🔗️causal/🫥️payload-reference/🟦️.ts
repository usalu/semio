/** 🫥️ Transport form of a large operation payload: the envelope carries its address, the bytes travel as one content-addressed
 * blob. Twin of `🦀️.rs`; shared rows in `🧫️fixtures/🔣️.json`. */
import { blake3Hex } from "../../../../../🔏️hash/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../🔖️sync-protocol/🟦️.ts";

export const REFERENCED_PAYLOAD_SCHEMA_PREFIX = "blob-ref/v1:";
export const REFERENCED_PAYLOAD_BYTES = 40;
export const REFERENCED_PAYLOAD_MINIMUM_BYTES = 1_024;
export const REFERENCED_PAYLOAD_MAXIMUM_BYTES = 262_144;
export const REFERENCED_PAYLOAD_CUT_BYTES = 262_144;
const INLINE_SCHEMAS: readonly string[] = ["semio.history.transition", "db.pathmap.v1"];
const SLOTS = ["diff", "inverse"] as const;

export type PayloadSlot = (typeof SLOTS)[number];

export type PayloadReference = Readonly<{ hash: string; length: number }>;

export class PayloadReferenceRefusal extends Error {
  readonly outcome: "malformed" | "length" | "hash";

  constructor(outcome: "malformed" | "length" | "hash") {
    super(`payload reference: ${outcome}`);
    this.name = "PayloadReferenceRefusal";
    this.outcome = outcome;
  }
}

/** 🔢️ The 40 wire bytes of one reference. */
export function payloadReferenceBytes(reference: PayloadReference): Uint8Array {
  const bytes = new Uint8Array(REFERENCED_PAYLOAD_BYTES);
  for (let index = 0; index < 32; index++) bytes[index] = Number.parseInt(reference.hash.slice(index * 2, index * 2 + 2), 16);
  new DataView(bytes.buffer).setBigUint64(32, BigInt(reference.length), true);
  return bytes;
}

/** 🔎️ The reference one payload carries; `null` for an inline payload. */
export function payloadReference(envelope: ExactWireMutationEnvelope, slot: PayloadSlot): PayloadReference | null {
  const { schema, payload } = envelope[slot];
  if (!schema.startsWith(REFERENCED_PAYLOAD_SCHEMA_PREFIX)) return null;
  if (payload.byteLength !== REFERENCED_PAYLOAD_BYTES) throw new PayloadReferenceRefusal("malformed");
  const length = new DataView(payload.buffer, payload.byteOffset + 32, 8).getBigUint64(0, true);
  if (length < 1n || length > BigInt(REFERENCED_PAYLOAD_MAXIMUM_BYTES)) throw new PayloadReferenceRefusal("length");
  return { hash: Array.from(payload.subarray(0, 32), (byte) => byte.toString(16).padStart(2, "0")).join(""), length: Number(length) };
}

/** 🧾️ Every reference a batch names, one per distinct blob. */
export function payloadReferences(envelopes: readonly ExactWireMutationEnvelope[]): PayloadReference[] {
  const found = new Map<string, PayloadReference>();
  for (const envelope of envelopes)
    for (const slot of SLOTS) {
      const reference = payloadReference(envelope, slot);
      if (reference) found.set(reference.hash, reference);
    }
  return [...found.values()];
}

/** ✂️ The sender's rule: a batch of `encodedBytes` over the cut carries every payload of at least
 * `REFERENCED_PAYLOAD_MINIMUM_BYTES` by reference. Answers the rewritten batch and the blobs to store before it is submitted. */
export function referencePayloads(
  envelopes: readonly ExactWireMutationEnvelope[],
  encodedBytes: number,
): Readonly<{ envelopes: readonly ExactWireMutationEnvelope[]; blobs: ReadonlyMap<string, Uint8Array> }> {
  const blobs = new Map<string, Uint8Array>();
  if (encodedBytes <= REFERENCED_PAYLOAD_CUT_BYTES) return { envelopes, blobs };
  const referenced = envelopes.map((envelope) => {
    let next = envelope;
    for (const slot of SLOTS) {
      const { schema, payload } = envelope[slot];
      if (payload.byteLength < REFERENCED_PAYLOAD_MINIMUM_BYTES || schema.startsWith(REFERENCED_PAYLOAD_SCHEMA_PREFIX) || INLINE_SCHEMAS.includes(schema)) continue;
      const hash = blake3Hex(payload);
      blobs.set(hash, payload);
      next = { ...next, [slot]: { schema: REFERENCED_PAYLOAD_SCHEMA_PREFIX + schema, payload: payloadReferenceBytes({ hash, length: payload.byteLength }) } };
    }
    return next;
  });
  return { envelopes: referenced, blobs };
}

/** 🧷️ Puts the fetched bytes back into one envelope once their length and hash agree. */
export function restorePayloads(envelope: ExactWireMutationEnvelope, blobs: ReadonlyMap<string, Uint8Array>): ExactWireMutationEnvelope {
  let next = envelope;
  for (const slot of SLOTS) {
    const reference = payloadReference(envelope, slot);
    if (!reference) continue;
    const bytes = blobs.get(reference.hash);
    if (!bytes || bytes.byteLength !== reference.length) throw new PayloadReferenceRefusal("length");
    if (blake3Hex(bytes) !== reference.hash) throw new PayloadReferenceRefusal("hash");
    next = { ...next, [slot]: { schema: envelope[slot].schema.slice(REFERENCED_PAYLOAD_SCHEMA_PREFIX.length), payload: bytes } };
  }
  return next;
}
