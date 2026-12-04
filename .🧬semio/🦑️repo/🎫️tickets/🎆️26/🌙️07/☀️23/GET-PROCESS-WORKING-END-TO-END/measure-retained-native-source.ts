/** 🎯 Measures the two native test selections while the parent retains the source lease. */
import { closeSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [receiptPath, ownerText, viewer, mesh, output] = process.argv.slice(2);
const owner = Number(ownerText), root = resolve(import.meta.dir, "../../../../../../..");
if (!receiptPath || !Number.isSafeInteger(owner) || owner <= 0 || !viewer || !mesh || !output)
 throw Error("Held native measurement arguments required");
const serialized = readFileSync(receiptPath, "utf8"), receipt = JSON.parse(serialized);
if (receipt.mode !== "root" || receipt.consistent !== true || receipt.liveRoot !== root || receipt.holderPid !== owner)
 throw Error("Invalid held native source receipt");
const repo = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const { readSnapshotPolicyV1 } = await import(pathToFileURL(join(repo, "📸️snapshot/🟦️.ts")).href);
const { selectedNativeSourceV1 } = await import(pathToFileURL(join(repo, "🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🟦️.ts")).href);
const manifest = openSync(receipt.snapshotRoot + "." + readSnapshotPolicyV1().storage.manifestFile, "r");
try {
 const check = () => {
  process.kill(owner, 0);
  if (readFileSync(receiptPath, "utf8") !== serialized) throw Error("Held source receipt changed");
 };
 const requests = Object.fromEntries(Object.entries({ viewer, mesh }).map(([name, file]) => {
  check();
  const identity = selectedNativeSourceV1({ root: receipt.snapshotRoot, cwd: receipt.snapshotRoot, file, receipt, manifest });
  return [name, identity];
 }));
 check();
 writeFileSync(output, JSON.stringify(requests, null, 2) + "\n", { flag: "wx" });
} finally { closeSync(manifest); }
