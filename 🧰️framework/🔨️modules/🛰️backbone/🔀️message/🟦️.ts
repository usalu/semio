/** 🔀️ Binary backbone message: the ordinal-tagged binary message codec and the document backbone message parsers. */

import type { ExactWireMutationEnvelope } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { decodeDocumentBackboneEnvelopeBatchExact, decodeLocalDocumentBackboneBatch } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { PACK_TAG_LIST, PACK_TAG_STR, PACK_TAG_STR_INLINE, packBuildSymbols, packEncodeString, packReadVarintBigInt } from "../../🎁️packs/🟦️.ts";
import { encodeSized, matchesEncoding, type ByteSink } from "../../📡️replication/🚪️io/💾️binary/🟦️.ts";
import { BACKBONE_GENESIS_MAXIMUM_BYTES, BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES } from "../../🪢️wire-contracts/🟦️.ts";

import { atomicBackbonePart } from "../../📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧩️atomic-group/🟦️.ts";

//#region 🔖️Backbone
//#region 🔀️BackboneMessage
export type BinaryBackboneMessage =
  | { readonly kind: "genesis"; readonly pack: Uint8Array }
  | { readonly kind: "mutations"; readonly envelopes: Uint8Array }
  | { readonly kind: "ack"; readonly opIds: readonly string[] }
  | { readonly kind: "member"; readonly owner: string; readonly slot: string; readonly childId: string; readonly envelopes: Uint8Array }
  | { readonly kind: "retract"; readonly mutationIds: readonly string[] };

/** 🏷️ The Rust `BackboneMessage` variant ordinal of each kind. */
const BACKBONE_MESSAGE_ORDINALS = { genesis: 0, mutations: 1, ack: 2, member: 3, retract: 4 } as const;

/** 🚶️ The admitted fields of one message as its canonical byte walk, and the byte bound of its kind. */
function backboneMessageWalk(message: BinaryBackboneMessage): Readonly<{ walk: (out: ByteSink) => void; admit: (length: number) => void }> {
  const maximum = message.kind === "genesis" ? BACKBONE_GENESIS_MAXIMUM_BYTES : BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES;
  const encoder = new TextEncoder();
  const checkedBytes = (value: Uint8Array) => {
    if (!(value instanceof Uint8Array) || value.length > maximum) throw new Error("backbone message: byte limit");
    return value;
  };
  const ids = message.kind === "ack" ? message.opIds : message.kind === "retract" ? message.mutationIds : null;
  const strings = ids ?? (message.kind === "member" ? [message.owner, message.slot, message.childId] : null);
  if (strings !== null) {
    if (strings.length > maximum / 2) throw new Error("backbone message: item limit");
    for (const value of strings) {
      if (typeof value !== "string" || value.length > maximum || encoder.encode(value).length > maximum || new TextDecoder("utf-8", { fatal: true }).decode(encoder.encode(value)) !== value) throw new Error("backbone message: invalid string");
    }
    if (message.kind === "member") checkedBytes(message.envelopes);
  } else if (message.kind === "genesis") checkedBytes(message.pack);
  else if (message.kind === "mutations") checkedBytes(message.envelopes);
  else throw new Error("backbone message: unknown kind");
  const symbols = strings !== null ? packBuildSymbols(strings) : [];
  const symbolIndex = new Map(symbols.map((value, index) => [value, index] as const));
  const string = (out: ByteSink, value: string): void => {
    const scratch: number[] = [];
    packEncodeString(value, symbolIndex, scratch);
    out.bytes(Uint8Array.from(scratch));
  };
  const walk = (out: ByteSink): void => {
    out.byte(1);
    out.byte(BACKBONE_MESSAGE_ORDINALS[message.kind]);
    out.varint(symbols.length);
    for (const symbol of symbols) {
      const bytes = encoder.encode(symbol);
      out.varint(bytes.length);
      out.bytes(bytes);
    }
    out.varint(message.kind === "member" ? 4 : 1);
    const byteField = (id: number, bytes: Uint8Array): void => {
      out.varint(id);
      out.byte(0x08);
      out.varint(bytes.length);
      out.bytes(bytes);
    };
    if (message.kind === "genesis") {
      byteField(0, message.pack);
    } else if (message.kind === "mutations") {
      byteField(0, message.envelopes);
    } else if (message.kind === "member") {
      for (const [id, value] of [message.owner, message.slot, message.childId].entries()) {
        out.varint(id);
        string(out, value);
      }
      byteField(3, message.envelopes);
    } else {
      out.byte(0);
      out.byte(PACK_TAG_LIST);
      out.varint(ids!.length);
      for (const value of ids!) string(out, value);
    }
  };
  const admit = (length: number): void => {
    if (length > maximum) throw new Error("backbone message: byte limit");
  };
  return { walk, admit };
}

/** 📤️ Canonical Store OpBinary: version, variant, symbol table and exact record fields. */
export function encodeBackboneMessage(message: BinaryBackboneMessage): Uint8Array {
  const { walk, admit } = backboneMessageWalk(message);
  return encodeSized(walk, admit);
}

/** 📥️ Bounded exact record decoding, with canonical bytes checked before admission. */
export function decodeBackboneMessage(bytes: Uint8Array): BinaryBackboneMessage {
  const message = borrowBackboneMessage(bytes);
  if (message.kind === "genesis") return { ...message, pack: message.pack.slice() };
  return message.kind === "mutations" || message.kind === "member" ? { ...message, envelopes: message.envelopes.slice() } : message;
}

/** 🏷️ Checks the complete Backbone record and reads its kind without taking ownership of any byte field. */
export function backboneMessageKindV1(bytes: Uint8Array): BinaryBackboneMessage["kind"] {
  return borrowBackboneMessage(bytes).kind;
}

/** 🫳️ The decoded message with its byte fields still views into `bytes`, for a caller that does not keep them. */
function borrowBackboneMessage(bytes: Uint8Array): BinaryBackboneMessage {
  if (!(bytes instanceof Uint8Array) || bytes.length === 0 || bytes.length > Math.max(BACKBONE_GENESIS_MAXIMUM_BYTES, BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES)) throw new Error("backbone message: byte limit");
  if (bytes[0] !== 1) throw new Error("backbone message: invalid format");
  const pos: [number] = [1];
  const natural = (maximum: number) => {
    const start = pos[0];
    const value = packReadVarintBigInt(bytes, pos);
    if (value > BigInt(maximum) || (pos[0] - start > 1 && bytes[pos[0] - 1] === 0)) throw new Error("backbone message: invalid count");
    return Number(value);
  };
  const tag = natural(BACKBONE_MESSAGE_ORDINALS.retract);
  if (tag === 0 && bytes.length > BACKBONE_GENESIS_MAXIMUM_BYTES) throw new Error("backbone message: byte limit");
  if (tag !== 0 && bytes.length > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES) throw new Error("backbone message: hot byte limit");
  const take = (length: number) => {
    if (length > bytes.length - pos[0]) throw new Error("backbone message: truncated bytes");
    const value = bytes.subarray(pos[0], pos[0] + length);
    pos[0] += length;
    return value;
  };
  const expectTag = (expected: number) => {
    if (take(1)[0] !== expected) throw new Error("backbone message: unexpected tag");
  };
  const text = () => new TextDecoder("utf-8", { fatal: true }).decode(take(natural(bytes.length - pos[0])));
  const symbols: string[] = [];
  const symbolCount = natural(bytes.length - pos[0]);
  for (let index = 0; index < symbolCount; index++) symbols.push(text());
  if (natural(4) !== (tag === BACKBONE_MESSAGE_ORDINALS.member ? 4 : 1)) throw new Error("backbone message: field count");
  const byteField = (id: number) => {
    if (natural(3) !== id) throw new Error("backbone message: field id");
    expectTag(0x08);
    return take(natural(bytes.length - pos[0]));
  };
  let message: BinaryBackboneMessage;
  if (tag === 0) {
    message = { kind: "genesis", pack: byteField(0) };
  } else if (tag === 1) {
    message = { kind: "mutations", envelopes: byteField(0) };
  } else if (tag === BACKBONE_MESSAGE_ORDINALS.member) {
    const stringField = (id: number) => {
      if (natural(3) !== id) throw new Error("backbone message: field id");
      const stringTag = take(1)[0];
      if (stringTag === PACK_TAG_STR_INLINE) return text();
      if (stringTag === PACK_TAG_STR) {
        const symbol = symbols[natural(symbols.length)];
        if (symbol !== undefined) return symbol;
      }
      throw new Error("backbone message: string tag");
    };
    message = { kind: "member", owner: stringField(0), slot: stringField(1), childId: stringField(2), envelopes: byteField(3) };
  } else {
    if (natural(0) !== 0) throw new Error("backbone message: field id");
    expectTag(PACK_TAG_LIST);
    const count = natural(Math.floor((bytes.length - pos[0]) / 2));
    const opIds: string[] = [];
    for (let index = 0; index < count; index++) {
      const stringTag = take(1)[0];
      if (stringTag === PACK_TAG_STR_INLINE) opIds.push(text());
      else if (stringTag === PACK_TAG_STR) {
        const symbol = symbols[natural(symbols.length)];
        if (symbol === undefined) throw new Error("backbone message: symbol reference");
        opIds.push(symbol);
      } else throw new Error("backbone message: string tag");
    }
    message = tag === BACKBONE_MESSAGE_ORDINALS.retract ? { kind: "retract", mutationIds: opIds } : { kind: "ack", opIds };
  }
  if (pos[0] !== bytes.length) throw new Error("backbone message: trailing bytes");
  if (!matchesEncoding(backboneMessageWalk(message).walk, bytes)) throw new Error("backbone message: noncanonical record");
  return message;
}

export type DocumentBackboneMessage = Readonly<{ message: Uint8Array; envelopes: readonly ExactWireMutationEnvelope[] }>;

/** 🪢 Admits one canonical hot mutation message and its exact bounded causal batch. The admitted `message` is the caller's own
 * array, held once; the envelopes own their payloads. */
export function parseDocumentBackboneMessage(message: Uint8Array): DocumentBackboneMessage {
  if (!(message instanceof Uint8Array) || message.length > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES) throw new Error("document backbone: hot byte limit");
  const parsed = borrowBackboneMessage(message);
  if (parsed.kind !== "mutations") throw new Error("document backbone: mutations required");
  const envelopes = decodeDocumentBackboneEnvelopeBatchExact(parsed.envelopes);
  return { message, envelopes };
}

export type DocumentBackboneTransportMessage =
  | (DocumentBackboneMessage & Readonly<{ kind: "batch" }>)
  | Readonly<{ kind: "atomic-part"; message: Uint8Array; part: Uint8Array }>;

/** 🧷️ Selects ordinary mutations for archive proof without copying the payload. */
export function documentBackboneHasOrdinaryMutationsV1(message: Uint8Array): boolean {
  const parsed = borrowBackboneMessage(message);
  if (parsed.kind === "retract") return false;
  if (parsed.kind !== "mutations") throw new Error("document backbone: mutations required");
  return atomicBackbonePart(parsed.envelopes) === undefined;
}

/** 🧵️ Checks the original outer envelope and selects atomic custody before ordinary batch decoding. */
export function parseDocumentBackboneTransportMessage(message: Uint8Array): DocumentBackboneTransportMessage {
  const parsed = borrowBackboneMessage(message);
  if (parsed.kind !== "mutations") throw new Error("document backbone: mutations required");
  if (atomicBackbonePart(parsed.envelopes) !== undefined) {
    return { kind: "atomic-part", message, part: parsed.envelopes.slice() };
  }
  return { kind: "batch", message, envelopes: decodeLocalDocumentBackboneBatch(parsed.envelopes) };
}

/** 🧷️ Identifies an exact atomic physical group without retaining its body. */
export function documentBackboneAtomicDigestV1(message: Uint8Array): string | null {
  const parsed = parseDocumentBackboneTransportMessage(message);
  if (parsed.kind !== "atomic-part") return null;
  const part = atomicBackbonePart(parsed.part);
  return part === undefined ? null : Array.from(part.digest, byte => byte.toString(16).padStart(2, "0")).join("");
}

/** 🔙️ Admits one canonical hot message an actor hands its store: a mutation batch, exactly as
 * {@link parseDocumentBackboneMessage} admits it, or the retraction of history transitions the hub refused. */
export function parseInboundDocumentBackboneMessage(message: Uint8Array): Uint8Array {
  if (!(message instanceof Uint8Array) || message.length > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES) throw new Error("document backbone: hot byte limit");
  if (borrowBackboneMessage(message).kind !== "retract") parseDocumentBackboneTransportMessage(message);
  return message.slice();
}
//#endregion 🔀️BackboneMessage
//#endregion 🔖️Backbone
