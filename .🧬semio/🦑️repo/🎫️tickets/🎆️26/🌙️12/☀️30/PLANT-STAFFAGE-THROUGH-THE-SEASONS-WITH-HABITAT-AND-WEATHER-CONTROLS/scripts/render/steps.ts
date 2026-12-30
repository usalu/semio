/** ⏱️ Where the time of one seasonal drawing goes. steps.ts <asset> <stage> [scale] */
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const [id, stage, scale = "50"] = process.argv.slice(2) as [string, string, string?];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { resolveRepresentation, DEFAULT_PRINT_PROFILE } = await import(`${S}/🖨️representation/🟦️.ts`);
const { depict, defaultDepictionOptions } = await import(`${S}/🎨️depiction/🟦️.ts`);
const { svgMarkup } = await import(`${S}/📤️export/🖼️svg/🟦️.ts`);
let last = performance.now();
const lap = (label: string): void => { const now = performance.now(); console.log(label.padEnd(24), Math.round(now - last), "ms", Math.round(process.memoryUsage().rss / 2 ** 20), "MB"); last = performance.now(); };
const asset = plantOf(id), season = JSON.parse(await Bun.file(seasonPath(id)).text()).season; lap("load");
const denominator = Number(scale), selector = { kind: "scale", scale: { denominator } } as const;

for (const at of [0.5, 0.75]) {
  const made = seasonedAsset(asset, season, { stage, progress: at, snow: 0, drought: 0, frost: 0 }); lap("transform");
  void made.representations[scale as "50"].geometry.elevation; lap("  drawing shapes");
  const state = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector); lap("evaluate");
  const scene = depict(state, { ...defaultDepictionOptions("realistic", "light-solid", "en", denominator, "elevation"), representation: selector, profile: { ...DEFAULT_PRINT_PROFILE, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } }); lap("depict");
  console.log("   svg", Math.round(svgMarkup(scene).length / 1024), "KB"); lap("svg");
}
