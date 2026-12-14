import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { PLANAR_VIEWPOINTS, SCALE_DENOMINATORS } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { VIEWS } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, depictResolved, resolveDepiction } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { sharedOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const unchecked = { id: "unchecked", title: { en: "", de: "" }, description: { en: "", de: "" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0, source: "illustrative" } as any;
const authored = SCALE_DENOMINATORS.filter((d) => asset.representations[`${d}`] && asset.representations[`${d}`].status !== "unavailable");
const queries: any[] = [...asset.poses.slice(0, 1).map((p: any) => ({ kind: "pose", pose: p.id })), ...asset.clips.slice(0, 1).flatMap((c: any) => [0.13, 0.61].map((f) => ({ kind: "clip", clip: c.id, timeS: c.durationS * f })))];
const h = (x: unknown) => createHash("sha1").update(JSON.stringify(x)).digest("hex");
let same = 0, diff = 0;
for (const q of queries) {
  const physical = evaluate(asset, q); const thermal = solveThermalAt(asset, q); const structure = solveStructure(physical);
  for (const d of authored) {
    const state = evaluate(asset, q, { kind: "scale", scale: { denominator: d } });
    const shared = sharedOf();
    const res = resolveDepiction(asset, { ...defaultDepictionOptions("realistic", "dark-line", "en", d, "elevation"), profile: unchecked });
    for (const vp of PLANAR_VIEWPOINTS) for (const view of VIEWS) {
      const o = { ...defaultDepictionOptions("realistic", view, "en", d, vp), profile: unchecked };
      const a = h(depict(state, o, { thermal, structure }).layers);
      const b = h(depictResolved(state, o, res, { thermal, structure }, shared).layers);
      a === b ? same++ : (diff++, console.log("DIFF", q, d, vp, view));
    }
  }
}
console.log(`${asset.id}: identical ${same}, different ${diff}`);
