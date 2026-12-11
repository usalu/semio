import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root, digest] = process.argv.slice(2);
const owner = new AbortController();
const stop = () => owner.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
const timeout = setTimeout(stop, 60 * 60 * 1000);
try {
  await withExistingCheckoutSnapshotV1(process.cwd(), root, owner.signal, async (snapshot) => {
    if (snapshot.digest !== digest) throw new Error("Layout source cut digest did not match");
    console.log(JSON.stringify({ pid: process.pid, root: snapshot.root, digest: snapshot.digest }));
    await new Promise<void>((resolve) => owner.signal.addEventListener("abort", () => resolve(), { once: true }));
  });
} finally {
  clearTimeout(timeout);
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
