/* every stage of one plant: depict time and resident memory */
import { appendFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const [out, id] = process.argv.slice(2) as [string, string];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions, loadAxonometric } = await import(`${S}/🎨️depiction/🟦️.ts`);
await loadAxonometric();
const asset = plantOf(id), season = JSON.parse(await Bun.file(seasonPath(id)).text()).season;
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const options = defaultDepictionOptions("realistic", "light-solid", "en", 50, "axonometric");
for (const { stage } of season.stages) {
  try {
    const made = seasonedAsset(asset, season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
    const state = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector);
    let peak = 0;
    const from = performance.now();
    depict(state, { ...options, representation: selector, profile: { ...options.profile, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } }, {}, { progress: () => { peak = Math.max(peak, process.memoryUsage().rss); } });
    const ms = Math.round(performance.now() - from);
    appendFileSync(out, `${id}\t${stage}\t${made.volumes["50"].body.length}\t${ms}\t${Math.round(Math.max(peak, process.memoryUsage().rss) / 2 ** 20)}\n`);
  } catch (error) {
    appendFileSync(out, `${id}\t${stage}\tERROR ${String((error as Error).message).slice(0, 120)}\n`);
  }
}
