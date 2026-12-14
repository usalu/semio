/** 📦️ Writes the world box of every body solid and the bone frames of staffage assets at every authored scale in the given poses as JSON lines: `bun extents.ts <out.jsonl> <pose,pose|default> <catalog root> <slug>...`.
 * @see ../../../☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts */
import { writeFileSync } from "node:fs";
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { extentOf, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [out, poseList, root, ...slugs] = process.argv.slice(2) as [string, string, string, ...string[]];
const entries = await assetPathsFromFiles(root);
const lines: string[] = [];
for (const slug of slugs) {
  const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
  for (const pose of poseList === "default" ? [asset.presentation.defaultPose] : poseList.split(","))
    for (const scale of SCALE_DENOMINATORS) {
      if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored") continue;
      const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } });
      const solids = worldSolids(asset, state.bones as never, scale);
      const all = extentOf(solids);
      lines.push(JSON.stringify({ slug, pose, scale, min: all.min, max: all.max, frames: Object.fromEntries(Object.entries(state.bones as Record<string, { frame: unknown }>).map(([id, b]) => [id, b.frame])), solids: solids.map((s) => ({ id: s.id, bone: s.bone, ...extentOf([s]) })) }));
      console.log(`${slug} ${pose} 1:${scale} ${all.min.map((v) => v.toFixed(4)).join("/")} to ${all.max.map((v) => v.toFixed(4)).join("/")} size ${all.max.map((v, k) => (v - all.min[k]!).toFixed(4)).join("/")}`);
    }
}
writeFileSync(out, lines.join("\n") + "\n");
