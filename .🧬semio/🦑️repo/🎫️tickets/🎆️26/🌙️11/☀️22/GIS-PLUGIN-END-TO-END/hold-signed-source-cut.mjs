import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [root, digest] = process.argv.slice(2);
if (!root || !/^[a-f0-9]{64}$/.test(digest ?? "")) throw new Error("Exact checkout root and digest required");
const workspace = process.cwd();
const module = pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href;
const {withExistingCheckoutSnapshotV1} = await import(module);
const control = new AbortController();
const cancel = () => control.abort(new Error("Signed retry source hold ended"));
process.once("SIGTERM", cancel);
process.once("SIGINT", cancel);
await withExistingCheckoutSnapshotV1(workspace, root, control.signal, async snapshot => {
  if (snapshot.digest !== digest) throw new Error("Retained checkout digest changed");
  console.log(JSON.stringify({kind: "hub-signed-cut-renewed", pid: process.pid, id: snapshot.id, digest: snapshot.digest, root: snapshot.root}));
  await new Promise(resolve => {
    const timeout = setTimeout(resolve, 60 * 60 * 1000);
    const stop = () => {
      clearTimeout(timeout);
      resolve();
    };
    if (control.signal.aborted) stop();
    else control.signal.addEventListener("abort", stop, {once: true});
  });
});
