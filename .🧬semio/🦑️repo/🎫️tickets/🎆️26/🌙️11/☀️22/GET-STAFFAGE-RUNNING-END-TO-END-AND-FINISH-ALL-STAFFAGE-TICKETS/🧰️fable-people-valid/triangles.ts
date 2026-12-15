/** 🔺 What a list of solids costs in the count of `volumes-monotonic`: `bun triangles.ts <asset document json> <body|thermal|structure>` prints per authored scale the solids and triangles of the list (the fixed tessellation of the rule) and, by kind, how many solids and triangles each kind holds, with the mean per solid.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts — `fixedTriangleCount` */
import { readFileSync } from "node:fs";
import { solidsOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { fixedTriangleCount } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts";

const [file, list] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
for (const d of ["50", "100", "200", "500"]) {
  const volume = asset.volumes[d];
  if (volume?.status !== "authored") continue;
  const solids = solidsOf(volume, list as never) as readonly { id: string; kind: string; sections?: unknown[] }[];
  const kinds = new Map<string, { n: number; t: number }>();
  for (const solid of solids) {
    const key = solid.kind === "loft" ? `loft/${solid.sections!.length}` : solid.kind;
    const entry = kinds.get(key) ?? { n: 0, t: 0 };
    entry.n++;
    entry.t += fixedTriangleCount([solid as never]);
    kinds.set(key, entry);
  }
  console.log(`1:${d} ${list}: ${solids.length} solids, ${fixedTriangleCount(solids as never)} triangles | ${[...kinds].sort((a, b) => b[1].t - a[1].t).map(([k, v]) => `${k} ${v.n}×${Math.round(v.t / v.n)}=${v.t}`).join(", ")}`);
}
