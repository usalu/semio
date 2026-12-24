/** ✂️ Removes files from a managed checkout snapshot and re-seals its ledger, receipt and name.
 * usage: repo tools exec --light bun -- <this file> <snapshot-root> <list.json: {new: path[]}> */
import {createHash} from "node:crypto";
import {chmodSync, lstatSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root, list] = process.argv.slice(2) as [string, string];
const receipt = JSON.parse(readFileSync(join(root, ".snapshot.json"), "utf8")) as {origin: string; digest: string; files: number; bytes: number};
await requireCheckoutSnapshotRootV1(root, receipt.origin);
const dropped = new Set((JSON.parse(readFileSync(list, "utf8")) as {new: string[]}).new);
for (const path of dropped) {
  receipt.bytes -= lstatSync(join(root, path)).size;
  receipt.files--;
  rmSync(join(root, path), {force: true});
}
const ledger = readFileSync(join(root, ".snapshot.rows"), "utf8").split("\n").filter(line => line && !dropped.has(line.split("\t")[1]!)).map(line => line + "\n").join("");
receipt.digest = createHash("sha256").update(ledger).digest("hex");
const sealed = join(dirname(root), receipt.digest.slice(0, 12));
for (const [name, text] of [[".snapshot.rows", ledger], [".snapshot.json", JSON.stringify(receipt) + "\n"]] as const) {
  chmodSync(join(root, name), 0o644);
  writeFileSync(join(root, name), text);
}
renameSync(root, sealed);
await requireCheckoutSnapshotRootV1(sealed, receipt.origin);
console.log(`[drop] removed ${dropped.size}, root ${sealed}`);
