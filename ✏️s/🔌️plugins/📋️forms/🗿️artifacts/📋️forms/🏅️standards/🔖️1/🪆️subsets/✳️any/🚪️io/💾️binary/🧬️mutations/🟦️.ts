/** 💾️ Binary representation of `forms.forms.mutations`: `format, ordinal, wire value of the payload`, byte-exact with the Rust `OpBinary`. */
import type { IntrinsicValue } from "@semio-tech/framework/value/schema";
import { PACK_TAG_LIST, PACK_TAG_STR, PACK_TAG_STR_INLINE, packByteCompare, packReadVarintBigInt } from "@semio-tech/framework/packs";

export type FormsMutationsBinary = Uint8Array;

/** 🔢️ Wire ordinals of the mutation names, in declaration order. */
export const FORMS_OP_NAMES = ["createStep", "deleteStep", "reorderStep", "renameStep", "changeStepDescription", "createBlock", "deleteBlock", "moveBlockToStep", "replaceBlock", "changeBlockField", "changeFormTitle", "commitResponse", "discardResponse", "changeStepCondition", "changeFormSetting"] as const;
export type FormsOpPayload = Extract<IntrinsicValue, { kind: "object" }>;
/** 📨️ One decoded operation; the payload keeps integer signedness, float bits, bytes and member order. */
export interface FormsOp { mutation: (typeof FORMS_OP_NAMES)[number]; payload: FormsOpPayload }

const FORMAT = 1, VALUE_FIELD = 1, MAX_DEPTH = 64, INTERNED_LENGTH = 128;
const TAG = { false: 0x01, true: 0x02, signed: 0x03, unsigned: 0x04, float: 0x05, bytes: 0x08, object: 0x10, value: 0x11, null: 0x12 } as const;

function symbolsOf(root: IntrinsicValue): string[] {
  const counts = new Map<string, number>(), pending: IntrinsicValue[] = [root], encoder = new TextEncoder();
  while (pending.length) {
    const node = pending.pop()!;
    if (node.kind === "text") counts.set(node.value, (counts.get(node.value) ?? 0) + 1);
    else if (node.kind === "array") for (const item of node.items) pending.push(item);
    else if (node.kind === "object") for (const member of node.members) pending.push(member.value);
  }
  return [...counts].filter(([text, count]) => count >= 2 || encoder.encode(text).length <= INTERNED_LENGTH).map(([text]) => text).sort(packByteCompare);
}

class Writer {
  private chunks: Uint8Array[] = [];
  private head: number[] = [];
  byte(value: number): void { this.head.push(value); }
  varint(value: bigint): void { for (; value >= 0x80n; value >>= 7n) this.byte(Number(value & 0x7fn) | 0x80); this.byte(Number(value)); }
  bytes(value: Uint8Array): void { this.varint(BigInt(value.length)); this.chunks.push(Uint8Array.from(this.head), value); this.head = []; }
  finish(): Uint8Array {
    this.chunks.push(Uint8Array.from(this.head));
    const result = new Uint8Array(this.chunks.reduce((total, chunk) => total + chunk.length, 0));
    this.chunks.reduce((at, chunk) => (result.set(chunk, at), at + chunk.length), 0);
    return result;
  }
}

/** 📤️ Encodes one operation; a value nested deeper than the wire limit is refused. */
export function encodeFormsOp(op: FormsOp): Uint8Array {
  const ordinal = FORMS_OP_NAMES.indexOf(op.mutation);
  if (ordinal < 0 || op.payload.kind !== "object") throw Error("Forms operation differs");
  const writer = new Writer(), encoder = new TextEncoder(), symbols = symbolsOf(op.payload), index = new Map(symbols.map((symbol, at) => [symbol, at]));
  writer.byte(FORMAT); writer.byte(ordinal); writer.varint(BigInt(symbols.length));
  for (const symbol of symbols) writer.bytes(encoder.encode(symbol));
  writer.varint(1n); writer.varint(BigInt(VALUE_FIELD)); writer.byte(TAG.value);
  const inline = (text: string): void => { writer.byte(PACK_TAG_STR_INLINE); writer.bytes(encoder.encode(text)); };
  const value = (node: IntrinsicValue, depth: number): void => {
    if (depth > MAX_DEPTH) throw Error("Forms operation exceeds the wire depth");
    switch (node.kind) {
      case "null": writer.byte(TAG.null); break;
      case "boolean": writer.byte(node.value ? TAG.true : TAG.false); break;
      case "unsigned": if (node.value < 0n || node.value >= 1n << 64n) throw Error("Forms unsigned value differs"); writer.byte(TAG.unsigned); writer.varint(node.value); break;
      case "signed": if (node.value < -(1n << 63n) || node.value >= 1n << 63n) throw Error("Forms signed value differs"); writer.byte(TAG.signed); writer.varint(node.value < 0n ? (-node.value << 1n) - 1n : node.value << 1n); break;
      case "float": writer.byte(TAG.float); for (let shift = 0n; shift < 64n; shift += 8n) writer.byte(Number((node.value.bits >> shift) & 0xffn)); break;
      case "text": { const at = index.get(node.value); if (at === undefined) inline(node.value); else { writer.byte(PACK_TAG_STR); writer.varint(BigInt(at)); } break; }
      case "bytes": writer.byte(TAG.bytes); writer.bytes(node.value); break;
      case "array": writer.byte(PACK_TAG_LIST); writer.varint(BigInt(node.items.length)); for (const item of node.items) value(item, depth + 1); break;
      case "object": writer.byte(TAG.object); writer.varint(BigInt(node.members.length)); for (const member of node.members) { inline(member.name); value(member.value, depth + 1); } break;
    }
  };
  value(op.payload, 0);
  return writer.finish();
}

/** 📥️ Decodes one operation; truncated, corrupt or non-canonical bytes are refused with an error. */
export function decodeFormsOp(bytes: Uint8Array): FormsOp {
  const refuse = (): never => { throw Error("Forms operation bytes differ"); };
  const mutation = FORMS_OP_NAMES[bytes[1] ?? -1] ?? refuse();
  if (bytes[0] !== FORMAT) refuse();
  const position: [number] = [2], decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  const byte = (): number => bytes[position[0]++] ?? refuse();
  const varint = (): bigint => packReadVarintBigInt(bytes, position);
  const count = (): number => { const length = varint(); return length > BigInt(bytes.length - position[0]) ? refuse() : Number(length); };
  const take = (): Uint8Array => { const length = count(), view = bytes.subarray(position[0], position[0] + length); position[0] += length; return view; };
  const symbols = Array.from({ length: count() }, () => decoder.decode(take()));
  const symbol = (): string => symbols[Number(varint())] ?? refuse();
  const text = (tag: number): string => tag === PACK_TAG_STR_INLINE ? decoder.decode(take()) : tag === PACK_TAG_STR ? symbol() : refuse();
  if (varint() !== 1n || varint() !== BigInt(VALUE_FIELD) || byte() !== TAG.value) refuse();
  const value = (depth: number): IntrinsicValue => {
    if (depth > MAX_DEPTH) refuse();
    const tag = byte();
    switch (tag) {
      case TAG.null: return { kind: "null" };
      case TAG.false: return { kind: "boolean", value: false };
      case TAG.true: return { kind: "boolean", value: true };
      case TAG.unsigned: return { kind: "unsigned", value: varint() };
      case TAG.signed: { const raw = varint(); return { kind: "signed", value: (raw >> 1n) ^ -(raw & 1n) }; }
      case TAG.float: { let bits = 0n; for (let shift = 0n; shift < 64n; shift += 8n) bits |= BigInt(byte()) << shift; return { kind: "float", value: { bits } }; }
      case TAG.bytes: return { kind: "bytes", value: take().slice() };
      case PACK_TAG_LIST: return { kind: "array", items: Array.from({ length: count() }, () => value(depth + 1)) };
      case TAG.object: return { kind: "object", members: Array.from({ length: count() }, () => ({ name: text(byte()), value: value(depth + 1) })) };
      default: return { kind: "text", value: text(tag) };
    }
  };
  const payload = value(0);
  if (payload.kind !== "object" || position[0] !== bytes.length) return refuse();
  const op: FormsOp = { mutation, payload }, canonical = encodeFormsOp(op);
  return canonical.length === bytes.length && canonical.every((octet, at) => octet === bytes[at]) ? op : refuse();
}
