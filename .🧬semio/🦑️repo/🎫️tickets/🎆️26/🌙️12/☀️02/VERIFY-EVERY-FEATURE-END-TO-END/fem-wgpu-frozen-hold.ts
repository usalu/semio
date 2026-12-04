import { readFile } from "node:fs/promises";
import { holdCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [receiptPath, holder] = process.argv.slice(2);
const receipt = JSON.parse(await readFile(receiptPath, "utf8")) as { origin: string; id: string; state: string };
const pid = Number(holder);
if (!Number.isSafeInteger(pid) || pid <= 0 || !/^[a-f0-9]{12}$/u.test(receipt.id)) throw Error("Exact live frozen builder required");
process.kill(pid, 0);
await holdCheckoutSnapshotV1(receipt.origin, receipt.id, receipt.state, pid);
