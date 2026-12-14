/** 📋️ Lists the evaluated shapes of one view (id, bone, role, fill and extent in metres) and the world extent of every body solid in that pose.
 * Usage: `repo tools exec bun -- shapes.ts <slug> <scale> <pose> <view>` */
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { extentOf, project, worldSolids, type Viewpoint } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [slug, scaleText, pose, view] = process.argv.slice(2) as [string, string, string, Viewpoint];
const entries = await assetPathsFromFiles();
const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
const scale = Number(scaleText);
const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } } as never);
const f = (n: number): string => n.toFixed(4);
for (const e of state.shapes[view]) {
  const points = e.rings.flat();
  const xs = points.map((p) => p.x), ys = points.map((p) => p.y);
  console.log(`shape ${e.shape.id} bone ${e.shape.bone} ${e.shape.role} ${e.shape.kind} filled ${(e.shape as { filled?: boolean }).filled} closed ${e.closed} x ${f(Math.min(...xs))}..${f(Math.max(...xs))} y ${f(Math.min(...ys))}..${f(Math.max(...ys))}`);
}
for (const solid of worldSolids(asset, state.bones, scale)) {
  const { min, max } = extentOf([solid]);
  const a = project(view, min[0]!, min[1]!, min[2]!), b = project(view, max[0]!, max[1]!, max[2]!);
  console.log(`solid ${solid.id} bone ${solid.bone} x ${f(Math.min(a.x, b.x))}..${f(Math.max(a.x, b.x))} y ${f(Math.min(a.y, b.y))}..${f(Math.max(a.y, b.y))}`);
}
