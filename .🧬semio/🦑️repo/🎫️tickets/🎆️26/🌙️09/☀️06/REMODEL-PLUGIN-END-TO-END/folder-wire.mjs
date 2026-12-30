/** 📬 Ticket-local prototype of the native memberless folder archive exchange. */
const requestMagic = new TextEncoder().encode("SEMIOL1I");
const responseMagic = new TextEncoder().encode("SEMIOL1O");
const encoder = new TextEncoder();
const u64max = (1n << 64n) - 1n;
const sequenceMax = (1n << 62n) - 1n;
const uint = (value, max) => typeof value === "number" && Number.isSafeInteger(value) && value >= 0 && value <= max;
const word = (value, max = u64max) => typeof value === "bigint" && value >= 0n && value <= max;
const bytes = (value, size) => value instanceof Uint8Array && value.length === size;
const validKey = (key, begin) => key && uint(key.instance, 0xffffffff) && key.instance !== 0 && word(key.sequence, sequenceMax) && key.sequence !== 0n && word(key.activation) && word(key.lifetime) && (begin ? key.activation === 0n && key.lifetime === 0n : key.activation !== 0n && key.lifetime !== 0n);
const label = (value) => {
  if (typeof value !== "string" || !value || [...value].length > 512 || /\p{Cc}/u.test(value) || [...value].some(char => { const cp = char.codePointAt(0); return cp >= 0xd800 && cp <= 0xdfff; })) throw new Error("folder-archive.label");
  const encoded = encoder.encode(value);
  if (encoded.length > 2048) throw new Error("folder-archive.label");
  return encoded;
};
const tags = Object.freeze({ begin: 1, page: 2, finish: 3, publish: 4, cancel: 5 });

/** 📤 Encode one request exactly as native FolderArchiveLoadRequest. */
export function encodeFolderRequest(request) {
  const tag = Object.hasOwn(tags, request?.action) ? tags[request.action] : 0;
  if (!tag || !validKey(request.key, tag === 1)) throw new Error("folder-archive.key");
  let document, schema, body = 0;
  if (tag === 1) {
    if (!uint(request.extent, 0xffffffff) || request.extent < 6 || !bytes(request.sha256, 32)) throw new Error("folder-archive.seal");
    document = label(request.document);
    schema = label(request.schema);
    body = 40 + document.length + schema.length;
  } else if (tag === 2) {
    if (!uint(request.offset, 0xffffffff) || !(request.bytes instanceof Uint8Array) || request.bytes.length < 1 || request.bytes.length > 4096) throw new Error("folder-archive.page");
    body = 4 + request.bytes.length;
  }
  const result = new Uint8Array(37 + body), view = new DataView(result.buffer), key = request.key;
  result.set(requestMagic); view.setUint32(8, key.instance, true); view.setBigUint64(12, key.activation, true); view.setBigUint64(20, key.lifetime, true); view.setBigUint64(28, key.sequence, true); result[36] = tag;
  if (tag === 1) {
    view.setUint32(37, request.extent, true); result.set(request.sha256, 41); view.setUint16(73, document.length, true); view.setUint16(75, schema.length, true); result.set(document, 77); result.set(schema, 77 + document.length);
  } else if (tag === 2) { view.setUint32(37, request.offset, true); result.set(request.bytes, 41); }
  return result;
}

/** 📥 Decode only a reply for the exact request and action. */
export function decodeFolderReply(request, reply) {
  const encoded = encodeFolderRequest(request);
  if (!(reply instanceof Uint8Array) || reply.length < 38 || !responseMagic.every((value, index) => reply[index] === value) || !encoded.subarray(8, 37).every((value, index) => reply[index + 8] === value)) throw new Error("folder-archive.reply");
  const view = new DataView(reply.buffer, reply.byteOffset, reply.byteLength), code = reply[37], tag = encoded[36], length = reply.length;
  if (code === 0 && length === 38) return { kind: "pending" };
  if (code === 1 && tag === 1 && length === 54) {
    const activation = view.getBigUint64(38, true), lifetime = view.getBigUint64(46, true);
    if (activation !== 0n && lifetime !== 0n) return { kind: "admitted", activation, lifetime };
  }
  if (code === 2 && tag === 2 && length === 42) {
    const through = view.getUint32(38, true), end = request.offset + request.bytes.length;
    if (end <= 0xffffffff && through > request.offset && through <= end) return { kind: "received", through };
  }
  if (length === 38 && ((code === 3 && tag === 3) || (code === 4 && tag === 4) || (code === 5 && tag === 5) || code === 6)) return { kind: ["pending", "admitted", "received", "verified", "submitted", "closed", "refused"][code] };
  throw new Error("folder-archive.reply");
}
