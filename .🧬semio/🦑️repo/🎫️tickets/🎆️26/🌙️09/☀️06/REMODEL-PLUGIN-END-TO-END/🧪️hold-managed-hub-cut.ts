import { once } from "node:events";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const owner = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const { withExistingCheckoutSnapshotV1 } = await import(pathToFileURL(owner).href);

const [sourceRoot, expectedDigest] = process.argv.slice(2);
if (!sourceRoot || !expectedDigest) throw new Error("Provide the issued source root and full digest");

const cancellation = new AbortController();
const release = () => cancellation.abort();
process.once("SIGINT", release);
process.once("SIGTERM", release);
const deadline = setTimeout(release, 90 * 60 * 1000);

try {
  await withExistingCheckoutSnapshotV1(workspace, sourceRoot, cancellation.signal, async snapshot => {
    if (snapshot.digest !== expectedDigest) throw new Error("The managed source receipt digest changed");
    console.log(JSON.stringify({ retained: snapshot.digest, root: snapshot.root, pid: process.pid }));
    if (!cancellation.signal.aborted) await once(cancellation.signal, "abort");
  });
} finally {
  clearTimeout(deadline);
  process.removeListener("SIGINT", release);
  process.removeListener("SIGTERM", release);
}

