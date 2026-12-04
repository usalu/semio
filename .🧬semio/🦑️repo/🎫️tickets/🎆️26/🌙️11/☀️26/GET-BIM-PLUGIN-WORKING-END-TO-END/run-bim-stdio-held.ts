import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const captureModule = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const { captureCheckoutSnapshotV1 } = await import(pathToFileURL(captureModule).href);
const cancellation = new AbortController();
const cancel = () => cancellation.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);

try {
  const snapshot = await captureCheckoutSnapshotV1({
    workspace,
    signal: cancellation.signal,
    onEvent: (line: string) => console.log(line),
  });
  cancellation.signal.throwIfAborted();
  console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest, files: snapshot.files }));
  const child = Bun.spawn(
    ["repo", "./📜️script.ts", "components", "describe", "stdio-bim", "--profile", "prototype", "--facet", "model", "--snapshot-root", snapshot.root],
    { cwd: workspace, stdin: "inherit", stdout: "inherit", stderr: "inherit", signal: cancellation.signal },
  );
  process.exitCode = await child.exited;
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
