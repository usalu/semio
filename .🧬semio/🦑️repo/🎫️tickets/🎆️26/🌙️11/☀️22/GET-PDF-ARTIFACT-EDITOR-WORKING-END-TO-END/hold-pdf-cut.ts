import { resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [source, digest] = process.argv.slice(2);
if (!source || !digest || !/^[a-f0-9]{64}$/u.test(digest)) throw new Error("Provide an exact managed checkout path and digest");
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
await withExistingCheckoutSnapshotV1(resolve("."), resolve(source), controller.signal, async snapshot => {
  if (snapshot.digest !== digest) throw new Error("The checkout digest does not match");
  console.log(`Holding PDF checkout ${snapshot.digest}`);
  while (!controller.signal.aborted) await Bun.sleep(500);
});
