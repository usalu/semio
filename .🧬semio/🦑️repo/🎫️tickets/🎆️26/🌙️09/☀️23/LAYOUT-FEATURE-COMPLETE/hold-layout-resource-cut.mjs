/** 🧾️ Holds the exact Layout source cut with the compiler resource provenance repair. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const workspace = process.cwd();
const sourceRoot = "/Users/ueli/.l/3f08/c/0de7914d82b0";
const sourceDigest = "0de7914d82b0ea148b6a8fbaa016fddf2ae6582823cb6d352e2b44b50f42e5c4";
const path = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧮️compiler/🦀️.rs";
const before = "8c58ba64176c0ad69a76dd626abf24a1124ae86fbc4c7600f7b30cd7bfbccd15";
const after = "6e8f78234c9e28c3b8b5401477f9d213c2c7939b7a008a5755f221f49eb80e30";
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const [held, fixed] = await Promise.all([readFile(resolve(sourceRoot, path)), readFile(resolve(workspace, path))]);
assert.equal(sha(held), before);
assert.equal(sha(fixed), after);

const api = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  await api.withProjectedCheckoutSnapshotV1({
    workspace, sourceDigest, signal: controller.signal,
    amendments: [{ path, before, after }], amendmentBytes: new Map([[path, fixed]]),
  }, async snapshot => {
    console.log("Pinned Layout guest source " + snapshot.digest + " " + snapshot.root);
    await delay(2_147_483_647, undefined, { signal: controller.signal });
  });
} catch (error) {
  if (!controller.signal.aborted) throw error;
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
