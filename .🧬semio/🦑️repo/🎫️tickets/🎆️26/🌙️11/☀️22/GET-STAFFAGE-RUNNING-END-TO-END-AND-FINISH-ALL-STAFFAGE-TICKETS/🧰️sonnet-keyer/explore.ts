import { readFileSync } from "node:fs";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { momentResidual } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
const id = process.argv[2]!;
const entry = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((c) => c.folder === id)!;
const asset = (JSON.parse(readFileSync(entry.path, "utf8")) as AssetDocument).asset as Asset;
const clip = asset.clips.find((c) => c.id === process.argv[3])!;
for (let t = 0; t < clip.durationS; t += 0.05) {
  const st = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
  const s = solveStructure(st);
  const r = momentResidual(s);
  const f = (b: string) => st.bones[b]!.frame.o.z.toFixed(3);
  console.log(t.toFixed(3), "com z", s.centreOfMass.z.toFixed(3), "x", s.centreOfMass.x.toFixed(3), "pelvis z", f("pelvis"), "foot l/r", f("foot-l"), f("foot-r"), "act", s.reactions.filter((x) => x.active).map((x) => `${x.anchor}:${x.fyN.toFixed(0)}@x${x.at.x.toFixed(2)}z${x.z.toFixed(3)}`).join(" "), "M", r.map((v) => v.toFixed(1)).join("/"));
}
