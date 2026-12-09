import assert from "node:assert/strict";
import { once } from "node:events";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";

const [sourceRoot, digest, duration] = process.argv.slice(2);
assert.match(digest, /^[a-f0-9]{64}$/u);
const durationMinutes = Number(duration);
assert.ok(Number.isInteger(durationMinutes) && durationMinutes >= 1 && durationMinutes <= 360);
const workspace = process.cwd();
const snapshotModule = await import(pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const release = new AbortController();
const ready = new AbortController();
const releaseCut = () => release.abort();
const expires = setTimeout(releaseCut, durationMinutes * 60_000);
const signalWait = once(release.signal, "abort");
process.once("SIGTERM", releaseCut);
process.once("SIGINT", releaseCut);
release.signal.addEventListener("abort", () => ready.abort(), { once: true });
try {
  await withAcceptanceSourceCutV1(workspace, sourceRoot, digest, ready.signal, snapshotModule.withExistingCheckoutSnapshotV1, async () => {
    console.log(JSON.stringify({ status: "held", sourceRoot, digest, durationMinutes, pid: process.pid }));
    await signalWait;
  });
} catch (error) {
  if (error !== ready.signal.reason) throw error;
} finally {
  clearTimeout(expires);
  process.removeListener("SIGTERM", releaseCut);
  process.removeListener("SIGINT", releaseCut);
}
console.log(JSON.stringify({ status: "released", sourceRoot, digest }));
