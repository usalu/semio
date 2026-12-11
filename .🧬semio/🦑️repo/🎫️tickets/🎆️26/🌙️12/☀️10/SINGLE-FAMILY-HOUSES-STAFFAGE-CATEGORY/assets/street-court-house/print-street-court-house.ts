/** 🖨️ Prints the print-suitability findings of the candidate for the named scales only, for the standard views and for every drawing of the set: `bun print-street-court-house.ts 200,500 [<shape id>:<the only view that keeps it>]`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { validateRanges } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { drawingsOf, planOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scales = (process.argv[2] ?? "50,100,200,500").split(",");
const [dropId, keepView] = (process.argv[3] ?? ":").split(":");
if (dropId !== "") for (const rep of Object.values(asset.representations) as { geometry: Record<string, { id: string }[]> }[]) for (const view of Object.keys(rep.geometry)) if (view !== keepView) rep.geometry[view] = rep.geometry[view]!.filter((shape) => shape.id !== dropId);
for (const scale of scales) {
  const one = { ...asset, representations: { [scale]: asset.representations[scale] } };
  for (const i of validateRanges(one as never, DEFAULT_PRINT_PROFILE) as readonly { code: string; path: string; message: { en: string } }[]) if (i.code !== "valid-range-gap") console.log(`PRINT ${i.code} ${i.path}: ${i.message.en}`);
  const s = measureSuitability(one as never, one.representations[scale] as never, Number(scale), DEFAULT_PRINT_PROFILE) as { suitable: boolean; minFeatureMm: number };
  console.log(`1:${scale} suitable ${s.suitable}`, JSON.stringify(s).slice(0, 1500));
  for (const drawing of drawingsOf(asset.representations[scale]) as readonly { id: string }[]) {
    const plan = planOf(asset as never, Number(scale) as never, drawing.id as never) as { asset: { representations: Record<string, unknown> } };
    const d = measureSuitability(plan.asset as never, plan.asset.representations[scale] as never, Number(scale), DEFAULT_PRINT_PROFILE) as { suitable: boolean; minFeatureMm: number; violations: readonly { check: string; shapes: readonly string[]; measuredMm: number; requiredMm: number }[] };
    console.log(`1:${scale} drawing ${drawing.id} suitable ${d.suitable} min feature ${d.minFeatureMm.toFixed(3)}`, d.violations.slice(0, 8).map((v) => `${v.check} ${v.shapes.join("+")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`).join("; "));
  }
}
