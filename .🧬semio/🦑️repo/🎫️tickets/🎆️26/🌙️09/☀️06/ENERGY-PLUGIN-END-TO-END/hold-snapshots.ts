/** 📌️ Holds the named checkout snapshots, or every one that exists at the start, so that no pruning removes them, until the given process ends.
 * usage: bun <this file> <pid> [id]... */
import {existsSync, readdirSync} from "node:fs";
import {resolve} from "node:path";
import {checkoutSnapshotBaseV1, holdCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const repo = resolve(import.meta.dirname, "../../../../../../.."), base = checkoutSnapshotBaseV1(repo), pid = Number(process.argv[2]);
const named = process.argv.slice(3), ids = named.length ? named : existsSync(base) ? readdirSync(base).filter(name => /^[a-f0-9]{12}$/u.test(name)) : [];
for (const id of ids) {await holdCheckoutSnapshotV1(repo, id); console.log("held " + id);}
console.log("holding " + ids.length);
const alive = (): boolean => {try {process.kill(pid, 0); return true;} catch {return false;}};
while (alive()) await Bun.sleep(2000);
console.log("released");
process.exit(0);
