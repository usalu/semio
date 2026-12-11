/** 🧾 Lists the print violations of every drawing of the architectural set of one scale of the candidate, measured on the twin asset the product draws the drawing from.
 *
 * `bun print-drawings-garden-veranda-house.ts <scale>` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { planOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, resolveRepresentation } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scale = Number(process.argv[2] ?? 500);
for (const drawing of asset.representations[String(scale)].drawings as { id: string }[]) {
  const twin = planOf(asset as never, scale, drawing.id as never).asset;
  const resolution = resolveRepresentation(twin, { denominator: scale } as never, DEFAULT_PRINT_PROFILE) as { kind: string; suitability?: { violations: readonly { check: string; shapes: readonly string[]; measuredMm: number; requiredMm: number }[] } };
  console.log(`1:${scale} ${drawing.id}: ${resolution.kind}`);
  for (const v of resolution.suitability?.violations ?? []) console.log(` ${v.check} ${v.shapes.join(" | ")} ${v.measuredMm.toFixed(3)} < ${v.requiredMm}`);
}
