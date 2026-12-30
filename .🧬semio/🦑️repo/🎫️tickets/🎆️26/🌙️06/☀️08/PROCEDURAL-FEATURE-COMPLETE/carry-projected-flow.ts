import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, originalDigest, outputArgument] = process.argv.slice(2);
if (!workspaceArgument || !originalDigest || !outputArgument) throw Error("workspace, exact capture digest, and output directory required");
const workspace = resolve(workspaceArgument);
const output = resolve(outputArgument);
const owner = pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { withProjectedCheckoutSnapshotV1 } = await import(owner.href);
const cancellation = new AbortController();
const interrupt = () => cancellation.abort(Error("projected Flow build cancelled"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  const signal = AbortSignal.any([cancellation.signal, AbortSignal.timeout(60 * 60 * 1000)]);
  await withProjectedCheckoutSnapshotV1({ workspace, sourceDigest: originalDigest, signal, onProgress: event => console.log(event.text) }, async snapshot => {
    console.log(JSON.stringify({ originalDigest, projectedDigest: snapshot.digest, path: snapshot.root, files: snapshot.files }));
    const args = ["fleet", "run", "--on", "any", "--seconds=3000", "cargo", "carried", "--source=" + snapshot.root,
      "--action=build", "--configuration=prototype", "--target=wasm32-wasip2", "--packages=semio-hub-flow-component",
      "--output=" + output, "--", "🌎️hub"];
    await new Promise<void>((complete, fail) => {
      const job = spawn("repo", args, { cwd: workspace, stdio: "inherit", signal });
      let failure: Error | undefined;
      job.once("error", error => { failure = error; });
      job.once("close", (code, termination) => {
        if (failure) fail(failure);
        else if (code === 0) complete();
        else fail(Error("Carried Flow compilation ended with " + (termination ?? code)));
      });
    });
  });
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
