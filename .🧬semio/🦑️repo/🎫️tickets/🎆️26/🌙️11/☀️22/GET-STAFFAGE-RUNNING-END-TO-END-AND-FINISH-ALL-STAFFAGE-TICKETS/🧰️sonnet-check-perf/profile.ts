import { readFileSync } from "node:fs";
import { SCALE_DENOMINATORS, PLANAR_VIEWPOINTS } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { VIEWS } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/🟦️.ts";
import { validateAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const path = process.argv[2]!;
const asset = JSON.parse(readFileSync(path, "utf8")).asset;
const acc: Record<string, { ms: number; n: number }> = {};
const time = <T,>(k: string, f: () => T): T => { const t = performance.now(); const r = f(); const e = acc[k] ??= { ms: 0, n: 0 }; e.ms += performance.now() - t; e.n++; return r; };
const unchecked = { id: "unchecked", title: { en: "", de: "" }, description: { en: "", de: "" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0, source: "illustrative" } as any;
time("validate", () => validateAsset(asset, {}));
const authored = SCALE_DENOMINATORS.filter((d) => asset.representations[`${d}`]?.status === "authored" || (asset.representations[`${d}`] && asset.representations[`${d}`].status !== "unavailable"));
console.log("authored", authored.join(","), "clips", asset.clips.map((c: any) => `${c.id}:${c.durationS}`).join(","), "poses", asset.poses.length);
const clipLimit = Number(process.argv[3] ?? 1);
const queries: any[] = asset.clips.slice(0, clipLimit).flatMap((clip: any) => [0, 0.5, 1].map((f) => ({ kind: "clip", clip: clip.id, timeS: clip.durationS * f })));
for (const q of queries) {
  const physical = time("evaluate-base", () => evaluate(asset, q));
  const thermal = time("thermal", () => solveThermalAt(asset, q));
  const structure = time("structure", () => solveStructure(physical));
  for (const d of authored) {
    const state = time("evaluate-scale", () => evaluate(asset, q, { kind: "scale", scale: { denominator: d } }));
    for (const vp of PLANAR_VIEWPOINTS) for (const view of VIEWS) time(`depict-${view}`, () => depict(state, { ...defaultDepictionOptions("realistic", view, "en", d, vp), profile: unchecked }, { thermal, structure }));
  }
}
for (const [k, v] of Object.entries(acc).sort((a, b) => b[1].ms - a[1].ms)) console.log(k.padEnd(24), (v.ms / 1000).toFixed(2) + "s", v.n, (v.ms / v.n).toFixed(1) + "ms/call");
