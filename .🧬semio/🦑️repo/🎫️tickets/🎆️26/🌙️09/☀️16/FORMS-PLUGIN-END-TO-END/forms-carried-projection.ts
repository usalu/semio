import { resolve } from "node:path";

const workspace = process.cwd();
const [sourceDigest, output] = process.argv.slice(2);
if (!/^[a-f0-9]{64}$/.test(sourceDigest ?? "") || !output) throw new Error("Provide a retained checkout digest and an output path");
const { withProjectedCheckoutSnapshotV1 } = await import(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const stop = new AbortController();
const interrupt = () => stop.abort(new Error("Interrupted"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
const deadline = AbortSignal.any([stop.signal, AbortSignal.timeout(35 * 60 * 1000)]);
let lastReported = 0;
try {
  const exitCode = await withProjectedCheckoutSnapshotV1({ workspace, sourceDigest, signal: deadline, onProgress(event) {
    if (Date.now() - lastReported < 8000) return;
    lastReported = Date.now();
    console.log(event.text);
  } }, async snapshot => {
    deadline.throwIfAborted();
    console.log(JSON.stringify({ retained: sourceDigest, projection: snapshot.digest, root: snapshot.root, files: snapshot.files, links: snapshot.links, bytes: snapshot.bytes }));
    const child = Bun.spawn(["repo", "fleet", "run", "--on=g1-m16", "--platform=darwin-arm64", "--capability=cargo", "--memory=3072", "--seconds=900", "cargo", "carried", "--source=" + snapshot.root, "--action=build", "--configuration=release", "--parallelism=1", "--target=wasm32-wasip2", "--packages=semio-hub-forms-component", "--output=" + output, "🌎️hub/🧩️compositions/📋️forms"], { cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    const cancelChild = () => child.kill("SIGINT");
    deadline.addEventListener("abort", cancelChild, { once: true });
    if (deadline.aborted) cancelChild();
    try {
      return await child.exited;
    } finally {
      deadline.removeEventListener("abort", cancelChild);
    }
  });
  process.exitCode = exitCode;
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
