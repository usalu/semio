import assert from "node:assert/strict";
import { createHash } from "node:crypto";

/** 📌 Checks the identity of the static site that serves the browser journey. */
export async function verifyServedReceipt(url: string, expected: string): Promise<void> {
  assert(/^[a-f0-9]{64}$/u.test(expected), "expected a lowercase SHA-256 for the candidate site receipt");
  const path = new URL(".semio-site.json", url);
  const response = await fetch(path, { cache: "no-store", redirect: "error", signal: AbortSignal.timeout(10_000) });
  assert(response.ok, `site receipt returned HTTP ${response.status} at ${path}`);
  const actual = createHash("sha256").update(new Uint8Array(await response.arrayBuffer())).digest("hex");
  assert.equal(actual, expected, `site receipt at ${path} does not match the candidate under test`);
}
