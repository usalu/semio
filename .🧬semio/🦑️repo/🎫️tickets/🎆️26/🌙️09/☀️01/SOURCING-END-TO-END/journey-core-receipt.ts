import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";

/** 🧾️ Verifies the actual stored Wasm response against the trusted bundle manifest. */
export async function coreReceipt(body: Promise<Uint8Array>, headerBytes: number, expected: { path: string; byteLength: number; sha256: string }) {
  const bytes = await body;
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  assert.equal(headerBytes, expected.byteLength, expected.path);
  assert.equal(bytes.byteLength, expected.byteLength, expected.path);
  assert.equal(sha256, expected.sha256, expected.path);
  return { path: expected.path, bytes: bytes.byteLength, sha256 };
}
