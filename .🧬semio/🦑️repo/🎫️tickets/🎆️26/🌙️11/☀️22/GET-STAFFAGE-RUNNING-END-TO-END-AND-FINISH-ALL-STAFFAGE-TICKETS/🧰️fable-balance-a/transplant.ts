/** 🌱️ Carries what this lane changed in an asset onto another state of the same catalog file, as a copy and never a write of the catalog: `bun transplant.ts <before file> <landing file> <target file> <out file>`. The clips and poses that differ between `before` and `landing` replace those of `target` by id, every other byte of `target` is kept; it refuses when `target` has changed one of them itself.
 * @see ./splice.ts — the spliced copy */
import { readBase, writeSpliced } from "./splice.ts";

const [beforeFile, landingFile, targetFile, out] = process.argv.slice(2) as [string, string, string, string];
const [before, landing, target] = [readBase(beforeFile), readBase(landingFile), readBase(targetFile)];
const asset = structuredClone(target.doc.asset);
const changed: Record<"clips" | "poses", string[]> = { clips: [], poses: [] };
for (const member of ["clips", "poses"] as const)
  for (const item of landing.doc.asset[member]) {
    const was = before.doc.asset[member].find((other: any) => other.id === item.id);
    if (JSON.stringify(was) === JSON.stringify(item)) continue;
    const index = asset[member].findIndex((other: any) => other.id === item.id);
    if (index < 0) throw new Error(`${member} "${item.id}" is not in ${targetFile}`);
    if (JSON.stringify(asset[member][index]) !== JSON.stringify(was) && JSON.stringify(asset[member][index]) !== JSON.stringify(item)) throw new Error(`${member} "${item.id}" has changed in ${targetFile} too`);
    asset[member][index] = structuredClone(item);
    changed[member].push(item.id);
  }
writeSpliced(target, asset, out, changed);
console.log(`carried clips ${changed.clips.join(", ") || "none"} and poses ${changed.poses.join(", ") || "none"} into ${out}`);
