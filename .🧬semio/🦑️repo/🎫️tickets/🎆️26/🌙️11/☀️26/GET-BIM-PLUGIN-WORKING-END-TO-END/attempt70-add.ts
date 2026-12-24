/** 🧩️ Adds files to a managed checkout snapshot (a capture only holds what the live tree has) and re-seals its ledger, receipt and name.
 * usage: repo tools exec --light bun -- <this file> <snapshot-root> <add.json: path -> sha256> */
import {createHash} from "node:crypto";
import {chmodSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {compareUtf8PathsV1, requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root, list] = process.argv.slice(2) as [string, string], store = "/Volumes/semio-store/v1/blobs";
const receipt = JSON.parse(readFileSync(join(root, ".snapshot.json"), "utf8")) as {origin: string; digest: string; files: number; bytes: number};
await requireCheckoutSnapshotRootV1(root, receipt.origin);
const rows = readFileSync(join(root, ".snapshot.rows"), "utf8").split("\n").filter(Boolean).map(line => ({path: line.split("\t")[1]!, line}));
for (const [path, sha] of Object.entries(JSON.parse(readFileSync(list, "utf8")) as Record<string, string>)) {
  if (rows.some(row => row.path === path) || existsSync(join(root, path))) throw Error("already captured: " + path);
  const data = readFileSync([join(store, sha.slice(0, 2), sha), join(store, sha)].find(existsSync)!), target = join(root, path);
  if (createHash("sha256").update(data).digest("hex") !== sha) throw Error("damaged blob: " + sha);
  mkdirSync(dirname(target), {recursive: true});
  writeFileSync(target, data);
  chmodSync(target, 0o444);
  rows.push({path, line: ["f", path, sha, "-"].join("\t")});
  receipt.files++;
  receipt.bytes += data.length;
}
const ledger = rows.sort((left, right) => compareUtf8PathsV1(left.path, right.path)).map(row => row.line + "\n").join("");
receipt.digest = createHash("sha256").update(ledger).digest("hex");
const sealed = join(dirname(root), receipt.digest.slice(0, 12));
writeFileSync(join(root, ".snapshot.rows"), ledger);
writeFileSync(join(root, ".snapshot.json"), JSON.stringify(receipt) + "\n");
renameSync(root, sealed);
await requireCheckoutSnapshotRootV1(sealed, receipt.origin);
console.log("[attempt70] sealed " + sealed);
