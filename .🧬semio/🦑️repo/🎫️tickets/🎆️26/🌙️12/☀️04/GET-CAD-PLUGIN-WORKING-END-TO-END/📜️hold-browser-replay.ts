import { fileURLToPath } from "node:url";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/\/$/u, "");
const root = "/Users/ueli/.lv/o/3f08/c/8c9bb20a5b0f";
const digest = "8c9bb20a5b0facce38337bf291abd074b92c812017372f017cdae1768d907331";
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
