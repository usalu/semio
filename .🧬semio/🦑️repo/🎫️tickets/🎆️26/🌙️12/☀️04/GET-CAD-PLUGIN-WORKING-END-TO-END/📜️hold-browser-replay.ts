import { fileURLToPath } from "node:url";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/\/$/u, "");
const [root, digest] = process.argv.slice(2);
if (!root || !digest || !/^[a-f0-9]{64}$/u.test(digest)) throw Error("Exact replay root and full digest required");
const controller = new AbortController();
const finish = () => controller.abort();
process.once("SIGINT", finish);
process.once("SIGTERM", finish);
const deadline = setTimeout(finish, 45 * 60 * 1000);
try {
  await withExistingCheckoutSnapshotV1(workspace, root, controller.signal, async snapshot => {
    if (snapshot.digest !== digest) throw Error("Exact browser replay cut required");
    console.log(JSON.stringify({ pid: process.pid, root, digest }));
    if (!controller.signal.aborted) await new Promise<void>(resolve => controller.signal.addEventListener("abort", () => resolve(), { once: true }));
  });
} finally {
  clearTimeout(deadline);
  process.removeListener("SIGINT", finish);
  process.removeListener("SIGTERM", finish);
}
