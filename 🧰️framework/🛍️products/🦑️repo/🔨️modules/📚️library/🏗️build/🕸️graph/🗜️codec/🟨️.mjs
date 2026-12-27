import { createHash } from "node:crypto";
import { gzipSync, gunzipSync } from "node:zlib";

const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const compress = bytes => gzipSync(bytes, { level: 1 });

/** 📦️ Compresses a graph record and identifies its compressed and expanded bytes.
 * @see ../📥️load/💾️owner-checkpoint/🧬️schema/🔣️.json */
export function encodeCheckpointRecordV1(plain, encode = compress) {
  const output = encode(plain);
  const bytes = Buffer.isBuffer(output) ? output : Buffer.from(output);
  const index = { bytes: bytes.length, hash: digest(bytes), plainBytes: plain.length, plainHash: digest(plain) };
  return { bytes, index };
}

/** 🔏️ Returns the expanded record only when it fits the budget and both byte identities hold.
 * @see ../💽️persist/🟨️.mjs */
export function decodeCheckpointRecordV1(bytes, index, maximumPlainBytes) {
  const { bytes: encodedSize, hash, plainBytes, plainHash } = index;
  if (!Number.isSafeInteger(maximumPlainBytes) || maximumPlainBytes < 0 ||
      !Number.isSafeInteger(plainBytes) || plainBytes < 0 || plainBytes > maximumPlainBytes ||
      bytes.length !== encodedSize || digest(bytes) !== hash) return undefined;
  try {
    const plain = gunzipSync(bytes, { maxOutputLength: Math.max(1, plainBytes) });
    return plain.length === plainBytes && digest(plain) === plainHash ? plain : undefined;
  } catch {
    return undefined;
  }
}
