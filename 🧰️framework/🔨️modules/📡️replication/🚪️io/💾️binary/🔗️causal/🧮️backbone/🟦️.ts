import { ENVELOPE_REFERENCES_MAXIMUM_BYTES, parseStoredReferenceLine } from "../../../../🎮️mutation/🧱️byte-reference/🟦️.ts";
import { encodeSized, matchesEncoding, type ByteSink } from "../../🟦️.ts";
import { EDIT_MAXIMUM_BYTES } from "../../../../🆔️ids/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../🔖️sync-protocol/🟦️.ts";

import { ATOMIC_BACKBONE_MAXIMUM_BYTES } from "./🧩️atomic-group/🟦️.ts";

const MUTATION_DAG_CAPACITY = 8_192;
const MUTATION_DAG_IDENTIFIER_BYTES = 256;

export const DOCUMENT_BACKBONE_BATCH_LIMITS = {
  maximumBytes: EDIT_MAXIMUM_BYTES,
  maximumEnvelopes: MUTATION_DAG_CAPACITY,
  maximumDependenciesPerEnvelope: MUTATION_DAG_CAPACITY,
  maximumTotalDependencies: MUTATION_DAG_CAPACITY,
  maximumTargetSegmentsPerEnvelope: MUTATION_DAG_CAPACITY,
  maximumTotalTargetSegments: MUTATION_DAG_CAPACITY,
  maximumIdentifierBytes: MUTATION_DAG_IDENTIFIER_BYTES,
  maximumSchemaBytes: MUTATION_DAG_IDENTIFIER_BYTES,
  maximumPayloadBytes: EDIT_MAXIMUM_BYTES,
} as const;

/** 📏️ The most diff and inverse payload bytes one shared operation of a batch carries together. */
export const DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES = EDIT_MAXIMUM_BYTES;

export type DocumentBackboneBatchLimits = Readonly<{
  maximumBytes: number;
  maximumEnvelopes: number;
  maximumDependenciesPerEnvelope: number;
  maximumTotalDependencies: number;
  maximumTargetSegmentsPerEnvelope: number;
  maximumTotalTargetSegments: number;
  maximumIdentifierBytes: number;
  maximumSchemaBytes: number;
  maximumPayloadBytes: number;
}>;

export class DocumentBackboneBatchError extends Error {
  readonly outcome: "limit" | "malformed";
  readonly reason: string;

  constructor(outcome: "limit" | "malformed", reason: string) {
    super(`document backbone batch: ${reason}`);
    this.name = "DocumentBackboneBatchError";
    this.outcome = outcome;
    this.reason = reason;
  }
}

const U64_MAXIMUM = 0xffff_ffff_ffff_ffffn;

function documentBackboneBatchLimit(name: keyof DocumentBackboneBatchLimits, value: number, maximum: number): number {
  if (!Number.isSafeInteger(value) || value < 0 || value > maximum) throw new Error(`document backbone batch: invalid ${name}`);
  return value;
}

function normalizedDocumentBackboneBatchLimits(limits: DocumentBackboneBatchLimits, ceiling: DocumentBackboneBatchLimits): DocumentBackboneBatchLimits {
  return {
    maximumBytes: documentBackboneBatchLimit("maximumBytes", limits.maximumBytes, ceiling.maximumBytes),
    maximumEnvelopes: documentBackboneBatchLimit("maximumEnvelopes", limits.maximumEnvelopes, MUTATION_DAG_CAPACITY),
    maximumDependenciesPerEnvelope: documentBackboneBatchLimit("maximumDependenciesPerEnvelope", limits.maximumDependenciesPerEnvelope, MUTATION_DAG_CAPACITY),
    maximumTotalDependencies: documentBackboneBatchLimit("maximumTotalDependencies", limits.maximumTotalDependencies, MUTATION_DAG_CAPACITY),
    maximumTargetSegmentsPerEnvelope: documentBackboneBatchLimit("maximumTargetSegmentsPerEnvelope", limits.maximumTargetSegmentsPerEnvelope, MUTATION_DAG_CAPACITY),
    maximumTotalTargetSegments: documentBackboneBatchLimit("maximumTotalTargetSegments", limits.maximumTotalTargetSegments, MUTATION_DAG_CAPACITY),
    maximumIdentifierBytes: documentBackboneBatchLimit("maximumIdentifierBytes", limits.maximumIdentifierBytes, MUTATION_DAG_IDENTIFIER_BYTES),
    maximumSchemaBytes: documentBackboneBatchLimit("maximumSchemaBytes", limits.maximumSchemaBytes, MUTATION_DAG_IDENTIFIER_BYTES),
    maximumPayloadBytes: documentBackboneBatchLimit("maximumPayloadBytes", limits.maximumPayloadBytes, ceiling.maximumPayloadBytes),
  };
}

/** 🚶️ The canonical byte walk of one causal batch. */
function walkDocumentBackboneBatch(envelopes: readonly ExactWireMutationEnvelope[], out: ByteSink): void {
  const encoder = new TextEncoder();
  const u64 = (value: bigint): void => {
    if (value < 0n || value > U64_MAXIMUM) throw new Error("document backbone batch: invalid u64");
    out.varint(value);
  };
  const blob = (value: Uint8Array): void => {
    out.varint(value.length);
    out.bytes(value);
  };
  const text = (value: string): void => blob(encoder.encode(value));
  out.varint(envelopes.length);
  for (const envelope of envelopes) {
    text(envelope.mutation_id);
    text(envelope.document_id);
    text(envelope.actor);
    out.varint(envelope.dependencies.length);
    for (const dependency of envelope.dependencies) text(dependency);
    if (envelope.observed === null) out.varint(0);
    else {
      out.varint(1);
      text(envelope.observed);
    }
    out.varint(envelope.target.length);
    for (const segment of envelope.target) text(segment);
    text(envelope.diff.schema);
    blob(envelope.diff.payload);
    text(envelope.inverse.schema);
    blob(envelope.inverse.payload);
    u64(envelope.timestamp.actor);
    u64(envelope.timestamp.physical_ms);
    u64(envelope.timestamp.logical);
    u64((envelope.transaction === null ? 0n : 1n) | (envelope.verb === null ? 0n : 2n) | (envelope.line === null ? 0n : 4n) | (envelope.references === undefined ? 0n : 8n));
    if (envelope.transaction !== null) {
      text(envelope.transaction.id);
      text(envelope.transaction.tool);
    }
    if (envelope.verb !== null) text(envelope.verb);
    if (envelope.line !== null) text(envelope.line);
    if (envelope.references !== undefined) text(envelope.references);
  }
}

/** 🧷️ Canonically encodes the exact causal batch retained by a document-backbone port. */
export function encodeDocumentBackboneEnvelopeBatchExact(envelopes: readonly ExactWireMutationEnvelope[]): Uint8Array {
  return encodeSized((out) => walkDocumentBackboneBatch(envelopes, out));
}

function readDocumentBackboneEnvelopeBatchAtExact(
  bytes: Uint8Array,
  initialPosition: number,
  suppliedLimits: DocumentBackboneBatchLimits,
  terminal: boolean,
  ceiling: DocumentBackboneBatchLimits = DOCUMENT_BACKBONE_BATCH_LIMITS,
  operationMaximum: number = DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES,
): Readonly<{ envelopes: readonly ExactWireMutationEnvelope[]; position: number }> {
  const limits = normalizedDocumentBackboneBatchLimits(suppliedLimits, ceiling);
  if (!(bytes instanceof Uint8Array)) throw new DocumentBackboneBatchError("malformed", "byte-array");
  if (!Number.isSafeInteger(initialPosition) || initialPosition < 0 || initialPosition > bytes.length) throw new DocumentBackboneBatchError("malformed", "position");
  if (terminal && bytes.length - initialPosition > limits.maximumBytes) throw new DocumentBackboneBatchError("limit", "batch-bytes");
  const maximumPosition = Math.min(bytes.length, initialPosition + limits.maximumBytes);
  const position: [number] = [initialPosition];
  const readU64 = (): bigint => {
    const start = position[0];
    let value = 0n;
    for (let index = 0; index < 10; index++) {
      if (position[0] >= maximumPosition && maximumPosition < bytes.length) throw new DocumentBackboneBatchError("limit", "batch-bytes");
      const byte = bytes[position[0]];
      if (byte === undefined) throw new DocumentBackboneBatchError("malformed", "truncated");
      position[0] += 1;
      const payload = BigInt(byte & 0x7f);
      if (index === 9 && ((byte & 0x80) !== 0 || payload > 1n)) throw new DocumentBackboneBatchError("malformed", "u64-overflow");
      value |= payload << BigInt(index * 7);
      if ((byte & 0x80) === 0) {
        if (position[0] - start > 1 && payload === 0n) throw new DocumentBackboneBatchError("malformed", "nonminimal-varint");
        return value;
      }
    }
    throw new DocumentBackboneBatchError("malformed", "u64-overflow");
  };
  const readCount = (maximum: number, reason: string): number => {
    const value = readU64();
    if (value > BigInt(maximum)) throw new DocumentBackboneBatchError("limit", reason);
    return Number(value);
  };
  const readBytes = (maximum: number, reason: string): Uint8Array => {
    const length = readCount(maximum, reason);
    if (length > maximumPosition - position[0]) {
      if (maximumPosition < bytes.length) throw new DocumentBackboneBatchError("limit", "batch-bytes");
      throw new DocumentBackboneBatchError("malformed", "truncated");
    }
    const value = bytes.slice(position[0], position[0] + length);
    position[0] += length;
    return value;
  };
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const readText = (maximum: number, reason: string): string => {
    try {
      return decoder.decode(readBytes(maximum, reason));
    } catch (error) {
      if (error instanceof DocumentBackboneBatchError) throw error;
      throw new DocumentBackboneBatchError("malformed", "utf8");
    }
  };
  const envelopeCount = readCount(limits.maximumEnvelopes, "envelopes");
  const envelopes: ExactWireMutationEnvelope[] = [];
  let totalDependencies = 0;
  let totalTargetSegments = 0;
  let totalPayloadBytes = 0;
  for (let envelopeIndex = 0; envelopeIndex < envelopeCount; envelopeIndex++) {
    const mutation_id = readText(limits.maximumIdentifierBytes, "identifier-bytes");
    const document_id = readText(limits.maximumIdentifierBytes, "identifier-bytes");
    const actor = readText(limits.maximumIdentifierBytes, "identifier-bytes");
    const dependencyCount = readCount(limits.maximumDependenciesPerEnvelope, "dependencies");
    if (dependencyCount > limits.maximumTotalDependencies - totalDependencies) throw new DocumentBackboneBatchError("limit", "dependencies");
    totalDependencies += dependencyCount;
    const dependencies: string[] = [];
    for (let dependencyIndex = 0; dependencyIndex < dependencyCount; dependencyIndex++) dependencies.push(readText(limits.maximumIdentifierBytes, "identifier-bytes"));
    const observedFlag = readU64();
    if (observedFlag > 1n) throw new DocumentBackboneBatchError("malformed", "observed-flag");
    const observed = observedFlag === 1n ? readText(limits.maximumIdentifierBytes, "identifier-bytes") : null;
    const targetCount = readCount(limits.maximumTargetSegmentsPerEnvelope, "target-segments");
    if (targetCount > limits.maximumTotalTargetSegments - totalTargetSegments) throw new DocumentBackboneBatchError("limit", "target-segments");
    totalTargetSegments += targetCount;
    const target: string[] = [];
    for (let segmentIndex = 0; segmentIndex < targetCount; segmentIndex++) target.push(readText(limits.maximumIdentifierBytes, "identifier-bytes"));
    const diffSchema = readText(limits.maximumSchemaBytes, "schema-bytes");
    const rowBytes = Math.min(operationMaximum, limits.maximumPayloadBytes - totalPayloadBytes);
    const diffPayload = readBytes(rowBytes, "payload-bytes");
    totalPayloadBytes += diffPayload.length;
    const inverseSchema = readText(limits.maximumSchemaBytes, "schema-bytes");
    const inversePayload = readBytes(rowBytes - diffPayload.length, "payload-bytes");
    totalPayloadBytes += inversePayload.length;
    const timestamp = { actor: readU64(), physical_ms: readU64(), logical: readU64() };
    const flags = readU64();
    if (flags > 0b1111n) throw new DocumentBackboneBatchError("malformed", "trailing-flags");
    const transaction = (flags & 0b01n) !== 0n ? { id: readText(limits.maximumIdentifierBytes, "identifier-bytes"), tool: readText(limits.maximumIdentifierBytes, "identifier-bytes") } : null;
    const verb = (flags & 0b10n) !== 0n ? readText(limits.maximumIdentifierBytes, "identifier-bytes") : null;
    const line = (flags & 0b100n) !== 0n ? readText(limits.maximumIdentifierBytes, "identifier-bytes") : null;
    const references = (flags & 0b1000n) !== 0n ? readText(ENVELOPE_REFERENCES_MAXIMUM_BYTES, "reference-bytes") : null;
    if (references !== null && parseStoredReferenceLine(references) === null) throw new DocumentBackboneBatchError("malformed", "references");
    envelopes.push({
      mutation_id,
      document_id,
      actor,
      dependencies,
      observed,
      target,
      diff: { schema: diffSchema, payload: diffPayload },
      inverse: { schema: inverseSchema, payload: inversePayload },
      timestamp,
      transaction,
      verb,
      line,
      ...(references === null ? {} : { references }),
    });
  }
  if (terminal && position[0] !== bytes.length) throw new DocumentBackboneBatchError("malformed", "trailing-bytes");
  if (!matchesEncoding((out) => walkDocumentBackboneBatch(envelopes, out), bytes.subarray(initialPosition, position[0]))) throw new DocumentBackboneBatchError("malformed", "noncanonical");
  return { envelopes, position: position[0] };
}

/** 🔐️ Decodes one bounded canonical causal batch without narrowing any Rust `u64` HLC limb. */
export function decodeDocumentBackboneEnvelopeBatchExact(
  bytes: Uint8Array,
  suppliedLimits: DocumentBackboneBatchLimits = DOCUMENT_BACKBONE_BATCH_LIMITS,
): readonly ExactWireMutationEnvelope[] {
  return readDocumentBackboneEnvelopeBatchAtExact(bytes, 0, suppliedLimits, true).envelopes;
}

/** 🏠️ Decodes a batch that stays on this device (guest port, folder, outbox): one operation may carry more than a shared
 * one, up to the batch bound. What leaves the device is judged by {@link isShareableOperation}. */
export function decodeLocalDocumentBackboneBatch(bytes: Uint8Array): readonly ExactWireMutationEnvelope[] {
  return readDocumentBackboneEnvelopeBatchAtExact(bytes, 0, DOCUMENT_BACKBONE_BATCH_LIMITS, true, DOCUMENT_BACKBONE_BATCH_LIMITS, DOCUMENT_BACKBONE_BATCH_LIMITS.maximumPayloadBytes).envelopes;
}

/** 📡️ Whether one operation is small enough for other people to receive it.
 * @see ../🦀️.rs */
export function isShareableOperation(envelope: ExactWireMutationEnvelope): boolean {
  return envelope.diff.payload.length + envelope.inverse.payload.length <= DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES;
}

const ATOMIC_DOCUMENT_LIMITS = {...DOCUMENT_BACKBONE_BATCH_LIMITS,
  maximumBytes: ATOMIC_BACKBONE_MAXIMUM_BYTES, maximumPayloadBytes: ATOMIC_BACKBONE_MAXIMUM_BYTES };

/** 🔐️ Decodes the sealed atomic carrier's canonical causal rows within the unchanged per-row limit. */
export function decodeAtomicDocumentBackboneBatch(bytes: Uint8Array): readonly ExactWireMutationEnvelope[] {
  return readDocumentBackboneEnvelopeBatchAtExact(bytes, 0, ATOMIC_DOCUMENT_LIMITS, true, ATOMIC_DOCUMENT_LIMITS).envelopes;
}

/** 🧭 Reads a bounded exact causal batch embedded at `position[0]` and advances to its terminal byte. */
export function readDocumentBackboneEnvelopeBatchExact(
  bytes: Uint8Array,
  position: [number],
  suppliedLimits: DocumentBackboneBatchLimits = DOCUMENT_BACKBONE_BATCH_LIMITS,
): Readonly<{ envelopes: readonly ExactWireMutationEnvelope[]; bytes: Uint8Array }> {
  const start = position[0];
  const decoded = readDocumentBackboneEnvelopeBatchAtExact(bytes, start, suppliedLimits, false);
  position[0] = decoded.position;
  return { envelopes: decoded.envelopes, bytes: bytes.slice(start, decoded.position) };
}

