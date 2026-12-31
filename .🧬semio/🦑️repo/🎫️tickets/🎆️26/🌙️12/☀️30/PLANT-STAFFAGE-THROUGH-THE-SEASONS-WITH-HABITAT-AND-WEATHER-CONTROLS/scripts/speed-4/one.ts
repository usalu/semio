/* one axonometric drawing in its own process: processor and wall time, peak resident memory, triangles by solid kind; BASE=<module tree> loads files from it instead of the live ones; one.ts <asset> <stage> [svg] */
import { plugin } from "bun";
import { existsSync, readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const base = process.env.BASE;
if (base) plugin({ name: "base", setup(build) {
  build.onLoad({ filter: /🧍️staffage\/🔨️modules\/.*\.ts$/u }, (args) => {
    const own = `${base}${args.path.slice(S.length)}`;
    return { contents: readFileSync(existsSync(own) ? own : args.path, "utf8"), loader: "ts" };
  });
} });
const [id, stage, out] = process.argv.slice(2) as [string, string, string?];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions, loadAxonometric } = await import(`${S}/🎨️depiction/🟦️.ts`);
const { svgMarkup } = await import(`${S}/📤️export/🖼️svg/🟦️.ts`);
const { poseSoup } = await import(`${S}/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts`);
const { frameDataOf, Slots } = await import(`${S}/🧊️volume/🧷️frames/🟦️.ts`);
const { lineLook } = await import(`${S}/🧊️volume/🎨️looks/🟦️.ts`);
await loadAxonometric();
const asset = plantOf(id), season = JSON.parse(await Bun.file(seasonPath(id)).text()).season;
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const made = seasonedAsset(asset, season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
const state = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector);
const options = defaultDepictionOptions("realistic", "light-solid", "en", 50, "axonometric");
let peak = 0;
const sample = (): void => { peak = Math.max(peak, process.memoryUsage().rss / 2 ** 20); };
const cpu = process.cpuUsage(), from = performance.now();
const scene = depict(state, { ...options, representation: selector, profile: { ...options.profile, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } }, {}, { progress: sample });
const used = process.cpuUsage(cpu), ms = Math.round(performance.now() - from);
sample();
const svg = svgMarkup(scene);
const max = Math.round(process.resourceUsage().maxRSS / 2 ** 20);
const frame = frameDataOf({ asset: made, views: ["light-solid"], theme: "light", mm: 0.05, longestMm: 10, looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": lineLook("light", "light-line") } }, slots: new Slots() }, state, {});
const soup = poseSoup(made, frame, new Map(), 50);
const kinds: Record<string, [number, number]> = {};
for (const p of soup.parts) { const k = (kinds[p.solid!.kind] ??= [0, 0]); k[0]++; k[1] += p.count; }
console.log(id, stage, "cpu", ((used.user + used.system) / 1e6).toFixed(1), "s wall", (ms / 1000).toFixed(1), "s peak", Math.round(peak), "max", max, "MB, svg", Math.round(svg.length / 1024), "kB, triangles", soup.indices.length / 3, JSON.stringify(kinds));
if (out) await Bun.write(out, svg);
