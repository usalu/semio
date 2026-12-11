/** 📏️ The print suitability of one person per authored scale, as the check CLI measures it: suit.ts <id|file.json> [scales,…] [--poses] prints the smallest stroke, gap and feature and every violation; with `--poses` also per pose that is no key pose (the asset measured with that pose alone), so the pose that carries a thin part is seen. A refit is tried against the printable sizes without the whole check.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts — `measureSuitability` */
import { join } from "node:path";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { DEFAULT_PRINT_PROFILE, measureSuitability } = await import(join(S, "🔨️modules", "🖨️representation", "🟦️.ts"));
const args = process.argv.slice(2).filter((a) => a !== "--poses");
const asset = readDoc(args[0]!).doc.asset;
const line = (label: string, a: any, scale: string): void => {
  const s = measureSuitability(a, a.representations[scale], Number(scale), DEFAULT_PRINT_PROFILE);
  console.log(`${label} ${s.suitable ? "suitable" : "UNSUITABLE"}: stroke ${s.minStrokeMm.toFixed(3)} gap ${s.minGapMm.toFixed(3)} feature ${s.minFeatureMm.toFixed(3)}${s.violations.map((v: any) => `; ${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`).join("")}`);
};
for (const scale of (args[1] ?? "50,100,200,500").split(",")) {
  line(`1:${scale}`, asset, scale);
  if (process.argv.includes("--poses")) for (const pose of asset.poses.filter((p: any) => !p.key)) line(`   ${pose.id}`, { ...asset, poses: asset.poses.filter((p: any) => p.key || p.id === pose.id) }, scale);
}
