/** 📬️ Native folder archive load requests and receipts, matched to the Rust ingress wire. */
const REQUEST_MAGIC = new TextEncoder().encode("SEMIOL1I");
const REPLY_MAGIC = new TextEncoder().encode("SEMIOL1O");
const encoder = new TextEncoder();
const U64_MAX = (1n << 64n) - 1n;
const SEQUENCE_MAX = (1n << 62n) - 1n;
/** 📏️ The maximum bytes offered in one folder archive page. */
export const DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1 = 4096;
const integer = (value: number, max: number): boolean => Number.isSafeInteger(value) && value >= 0 && value <= max;
const word = (value: bigint, max = U64_MAX): boolean => typeof value === "bigint" && value >= 0n && value <= max;

/** 🪪️ An operation bound to one live guest lifetime; begin uses zero activation and lifetime. */
export type FolderArchiveLoadKeyV1 = Readonly<{ instance: number; activation: bigint; lifetime: bigint; sequence: bigint }>;
/** 🔢️ The exact operation ID reserved for this folder sequence, or null when the sequence is invalid. */
export function folderArchiveLoadOperationV1(key: FolderArchiveLoadKeyV1): bigint | null {
  return word(key.sequence, SEQUENCE_MAX) && key.sequence !== 0n ? (1n << 62n) | key.sequence : null;
}
type BeginFolderArchiveV1<Kind extends "begin" | "begin-copy"> = Readonly<{
  kind: Kind;
  seal: Readonly<{ bytes: number; sha256: Uint8Array }>;
  document: string;
  schema: string;
}>;

/** 📥️ One bounded request in the native folder archive exchange. */
export type FolderArchiveLoadRequestV1 = Readonly<{ key: FolderArchiveLoadKeyV1; action:
  | BeginFolderArchiveV1<"begin">
  | BeginFolderArchiveV1<"begin-copy">
  | Readonly<{ kind: "page"; offset: number; bytes: Uint8Array }>
  | Readonly<{ kind: "finish" | "publish" | "cancel" }>
}>;
/** 📤️ The receipt for the exact request, or a pending or refused turn. */
export type FolderArchiveLoadReplyV1 =
  | Readonly<{ kind: "pending" | "verified" | "submitted" | "closed" | "refused" }>
  | Readonly<{ kind: "admitted"; activation: bigint; lifetime: bigint }>
  | Readonly<{ kind: "received"; through: number }>;

function validKey(key: FolderArchiveLoadKeyV1, begin: boolean): boolean {
  return integer(key.instance, 0xffffffff) && key.instance !== 0 && word(key.sequence, SEQUENCE_MAX) && key.sequence !== 0n && word(key.activation) && word(key.lifetime) && (begin ? key.activation === 0n && key.lifetime === 0n : key.activation !== 0n && key.lifetime !== 0n);
}

function label(value: string): Uint8Array {
  if (typeof value !== "string" || !value || [...value].length > 512 || /\p{Cc}/u.test(value) || [...value].some(char => { const cp = char.codePointAt(0)!; return cp >= 0xd800 && cp <= 0xdfff; })) throw new Error("folder-archive.label");
  const encoded = encoder.encode(value);
  if (encoded.length > 2048) throw new Error("folder-archive.label");
  return encoded;
}

/** 📤️ Encodes one bounded, lifetime-scoped native folder request. */
export function encodeFolderArchiveLoadRequestV1(request: FolderArchiveLoadRequestV1): Uint8Array {
  const { key, action } = request;
  const tag = action.kind === "begin" ? 1 : action.kind === "begin-copy" ? 6 : action.kind === "page" ? 2 : action.kind === "finish" ? 3 : action.kind === "publish" ? 4 : action.kind === "cancel" ? 5 : 0;
  if (!tag || !validKey(key, tag === 1 || tag === 6)) throw new Error("folder-archive.key");
  let document: Uint8Array | undefined, schema: Uint8Array | undefined, body = 0;
  if ((action.kind === "begin" || action.kind === "begin-copy")) {
    if (!integer(action.seal.bytes, 0xffffffff) || action.seal.bytes < 6 || !(action.seal.sha256 instanceof Uint8Array) || action.seal.sha256.length !== 32) throw new Error("folder-archive.seal");
    document = label(action.document); schema = label(action.schema); body = 40 + document.length + schema.length;
  } else if (action.kind === "page") {
    if (!integer(action.offset, 0xffffffff) || !(action.bytes instanceof Uint8Array) || action.bytes.length < 1 || action.bytes.length > DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1) throw new Error("folder-archive.page");
    body = 4 + action.bytes.length;
  }
  const result = new Uint8Array(37 + body), view = new DataView(result.buffer);
  result.set(REQUEST_MAGIC); view.setUint32(8, key.instance, true); view.setBigUint64(12, key.activation, true); view.setBigUint64(20, key.lifetime, true); view.setBigUint64(28, key.sequence, true); result[36] = tag;
  if ((action.kind === "begin" || action.kind === "begin-copy")) {
    view.setUint32(37, action.seal.bytes, true); result.set(action.seal.sha256, 41); view.setUint16(73, document!.length, true); view.setUint16(75, schema!.length, true); result.set(document!, 77); result.set(schema!, 77 + document!.length);
  } else if (action.kind === "page") { view.setUint32(37, action.offset, true); result.set(action.bytes, 41); }
  return result;
}

/** 🔎️ Whether bytes carry the native folder-reply magic, before decoding its receipt. */
export function isFolderArchiveLoadReplyBytes(bytes: Uint8Array): boolean {
  return bytes.length >= REPLY_MAGIC.length && REPLY_MAGIC.every((byte, index) => bytes[index] === byte);
}

/** 📥️ Decodes a receipt only for the exact request, action and bounded page frontier. */
export function decodeFolderArchiveLoadReplyV1(request: FolderArchiveLoadRequestV1, bytes: Uint8Array): FolderArchiveLoadReplyV1 | null {
  let encoded: Uint8Array;
  try { encoded = encodeFolderArchiveLoadRequestV1(request); } catch { return null; }
  if (!isFolderArchiveLoadReplyBytes(bytes) || bytes.length < 38 || !encoded.subarray(8, 37).every((byte, index) => bytes[index + 8] === byte)) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), code = bytes[37], length = bytes.length, action = request.action;
  if (code === 0 && length === 38) return { kind: "pending" };
  if (code === 1 && (action.kind === "begin" || action.kind === "begin-copy") && length === 54) {
    const activation = view.getBigUint64(38, true), lifetime = view.getBigUint64(46, true);
    if (activation !== 0n && lifetime !== 0n) return { kind: "admitted", activation, lifetime };
  }
  if (code === 2 && action.kind === "page" && length === 42) {
    const through = view.getUint32(38, true), end = action.offset + action.bytes.length;
    if (end <= 0xffffffff && through > action.offset && through <= end) return { kind: "received", through };
  }
  if (length === 38) {
    if (code === 3 && action.kind === "finish") return { kind: "verified" };
    if (code === 4 && action.kind === "publish") return { kind: "submitted" };
    if (code === 5 && action.kind === "cancel") return { kind: "closed" };
    if (code === 6) return { kind: "refused" };
  }
  return null;
}
