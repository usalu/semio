/** 🔬️ For the units of a receipt whose dep-info has no base directory: does the package directory resolve their relative sources to the compiled root, once a closed workspace mirror is read as the authored file? Usage: bun inspect-provenance-base.ts <receipt.json> */
import { authoredCargoSourceV1, decodeCargoProvenanceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
const observation = decodeCargoProvenanceV1(readFileSync(process.argv[2]!, "utf8"));
const seen = { units: 0, plain: 0, authored: 0, present: 0 };
for (const unit of observation.units) {
  const message = unit.message as any, deps = unit.depInfo.filter(dep => dep.baseDirectory === null);
  if (!message.package_id.startsWith("path+file:") || !deps.length) continue;
  seen.units++;
  const base = dirname(message.manifest_path), resolved = deps.flatMap(dep => dep.sources.map(source => resolve(base, source)));
  if (resolved.includes(resolve(message.target.src_path))) seen.plain++;
  if (resolved.map(authoredCargoSourceV1).includes(resolve(message.target.src_path))) seen.authored++;
  if (resolved.every(path => existsSync(path))) seen.present++;
}
console.log(seen);
