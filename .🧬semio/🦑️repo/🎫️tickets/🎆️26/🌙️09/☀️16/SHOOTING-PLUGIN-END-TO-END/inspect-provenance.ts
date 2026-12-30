/** 🔬️ Counts, per observed unit of a Cargo provenance receipt, whether it names any repository source, and why not. Usage: bun inspect-provenance.ts <receipt.json> */
import { decodeCargoProvenanceV1, cargoProvenanceSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { readFileSync } from "node:fs";
const observation = decodeCargoProvenanceV1(readFileSync(process.argv[2]!, "utf8"));
const roots = { repository: observation.cwd, build: observation.buildDirectory!, cargoHome: process.env.CARGO_HOME ?? `${process.env.HOME}/.cargo` };
console.log(roots, "units", observation.units.length);
const groups = new Map<string, { count: number; sample: unknown }>();
for (const unit of observation.units) {
  const message = unit.message as any;
  if (!message.package_id.startsWith("path+file:")) continue;
  const rows = unit.inputs.filter(input => input.kind === "file" && input.sha256 && cargoProvenanceSourceV1(input.path, roots));
  const why = rows.length ? "rows" : !unit.depInfo.length ? "no dep-info" : unit.depInfo.every(dep => dep.baseDirectory === null) ? "no base directory" : unit.inputs.length ? "inputs outside repository" : "no inputs";
  const key = `${why} fresh=${message.fresh}`;
  const group = groups.get(key) ?? { count: 0, sample: { id: message.package_id, files: message.filenames, depInfo: unit.depInfo.map(dep => ({ path: dep.path, base: dep.baseDirectory, sources: dep.sources.slice(0, 3) })), inputs: unit.inputs.slice(0, 3).map(input => [input.path, input.kind]) } };
  group.count++;
  groups.set(key, group);
}
console.log(JSON.stringify([...groups], null, 1));
