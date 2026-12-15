/** 🪡 Leaves no filled body shape below the print feature: measures the suitability of every authored representation of a plant under the office-laser profile at its scale and at both ends of its valid range, over every pose (the measure of the catalog check, rules suitability-feature and range-end-feature), and turns each filled `body` shape the measure names into the unfilled outline of its solids, a line of its pen. Repeats until the measure names none; shapes of other kinds it names are listed and left (exit code 1). Only the `filled` values are rewritten in the text.
 * Usage: bun thin.ts <asset json, rewritten in place>
 * @see ./bodies.ts
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts */
import { readFileSync, writeFileSync } from "node:fs";
import { measureSuitability, printProfile } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { apply, span } from "./splice.ts";

const file = process.argv[2]!;
const profile = printProfile("office-laser");
let text = readFileSync(file, "utf8");
let others: string[] = [];
let turned = 0;
for (let round = 0; round < 6; round++) {
  const asset = JSON.parse(text).asset;
  const root = span(text, 0, ["asset"]).start;
  const edits: { start: number; end: number; text: string }[] = [];
  others = [];
  for (const [d, rep] of Object.entries<any>(asset.representations)) {
    if (rep.status !== "authored") continue;
    const named = new Set<string>();
    for (const end of new Set([Number(d), rep.validRange.minDenominator, rep.validRange.maxDenominator])) for (const violation of measureSuitability(asset, rep, end, profile).violations) if (violation.check === "feature") for (const id of violation.shapes) named.add(id);
    for (const view of ["elevation", "front", "plan"])
      (rep.geometry[view] as any[]).forEach((shape, at) => {
        if (!named.has(shape.id) || shape.filled !== true) return;
        if (shape.kind !== "body") return void others.push(`1:${d} ${view} ${shape.id} (${shape.kind})`);
        edits.push({ ...span(text, root, ["representations", d, "geometry", view, at, "filled"]), text: "false" });
        console.log(`1:${d} ${view} ${shape.id}: outline, below the print feature as a face`);
      });
  }
  if (edits.length === 0) break;
  turned += edits.length;
  text = apply(text, edits);
}
if (turned > 0) writeFileSync(file, text);
for (const line of new Set(others)) console.log(`left as it is: ${line}`);
console.log(`thin: ${turned} body shape(s) turned into outlines, ${new Set(others).size} other shape(s) below the print feature`);
process.exit(others.length === 0 ? 0 : 1);
