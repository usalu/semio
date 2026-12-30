/** 🔬️ Prints what the print suitability of one scale measures (view, pose, shape of every violation) for the candidate next to this script. */
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const doc = await Bun.file(`${import.meta.dir}/🔣️.json`).json();
const scale = Number(process.argv[2] ?? 50);
const requested = Number(process.argv[3] ?? scale);
for (const pose of doc.asset.poses.filter((p: { key?: boolean }) => p.key !== true)) {
  const result = measureSuitability(doc.asset, doc.asset.representations[`${scale}`], requested, DEFAULT_PRINT_PROFILE, [pose.id]) as unknown as { violations: unknown; minFeatureMm: number };
  console.log("[DEBUG]", scale, requested, pose.id, result.minFeatureMm, JSON.stringify(result.violations).slice(0, 700));
}
