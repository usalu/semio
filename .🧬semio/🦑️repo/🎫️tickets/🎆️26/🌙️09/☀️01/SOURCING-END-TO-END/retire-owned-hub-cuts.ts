import { execFileSync } from "node:child_process";
import { existsSync, lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const snapshot = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const base = snapshot.checkoutSnapshotBaseV1(workspace);
const protocol = snapshot.checkoutSnapshotProtocolV1();
const live = "c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0";
const old = new Map([
  ["cf17b5831958", "cf17b583195861e08628033a3ddfefcc9359167e1619fd5c845cb65033beb5a3"],
  ["44cd0503f2db", "44cd0503f2dbdf05a215ec4fb82c70474017dc28e54ce37c8d73e8d90cdbc244"],
  ["92341095ddbd", "92341095ddbde768f59d060a30a98831006a0c18a248a216248bc8ec1d9a6ebb"],
]);
const id = process.argv[2] ?? "";
const mode = process.argv[3] ?? "";
const digest = old.get(id);
if (!digest || !["--verify", "--retire"].includes(mode) || process.platform !== "darwin") throw Error("Exact owned retirement selection required");
const processField = (pid: number, field: string) => execFileSync("ps", ["-p", String(pid), "-o", field + "="], { encoding: "utf8" }).trim();
const verify = (cut: string) => {
  const directory = join(base, snapshot.checkoutSnapshotIdV1(cut));
  const stats = lstatSync(directory);
  if (!stats.isDirectory() || stats.isSymbolicLink()) throw Error("Physical snapshot directory required");
  const receipt = JSON.parse(readFileSync(join(directory, protocol.receiptName), "utf8"));
  if (receipt.digest !== cut || receipt.origin !== workspace) throw Error("Snapshot source authority differs");
};
const freeBytes = () => { const volume = statfsSync(workspace); return volume.bavail * volume.bsize; };
const holder = processField(29220, "args");
if (!holder.includes("hub-snapshot-hold.ts") || !holder.endsWith(live) || processField(29220, "ppid") !== "29193" || processField(6078, "pid") !== "6078") throw Error("Current Hub source custody changed");
verify(live);
const candidate = join(base, id);
if (!existsSync(candidate)) { console.log(JSON.stringify({ id, present: false, freeBytes: freeBytes() })); process.exit(0); }
verify(digest);
const before = freeBytes();
const retired = mode === "--retire" ? await snapshot.retireCheckoutSnapshotV1({ workspace, id }) : false;
verify(live);
console.log(JSON.stringify({ id, present: existsSync(candidate), retired, before, after: freeBytes() }));
