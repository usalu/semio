import { basename, dirname } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const owner = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/📦️installed-frontend/🟦️.ts";
const { captureInstalledFrontendProofV1 } = await import(new URL(owner, pathToFileURL(`${root}/`)).href);
const duration = 60_000;
const deadline = performance.now() + duration;
const control = {
  signal: AbortSignal.timeout(duration),
  remainingMilliseconds: () => deadline - performance.now(),
  publish: () => {},
  yieldContinuation: () => new Promise(resolve => setImmediate(resolve)),
};
const proof = await captureInstalledFrontendProofV1(root, control, {
  ...process.env,
  SEMIO_BUILD_MODE: process.argv[2] ?? "release",
});
console.info(JSON.stringify({
  generation: basename(dirname(proof.executable.path)),
  executableSha256: proof.executable.digest,
  executableBytes: proof.executable.bytes,
  dispatcherSha256: proof.dispatcher?.digest,
  releaseReceiptSha256: proof.releaseReceipt?.digest,
  mode: proof.record.mode,
}, null, 2));
