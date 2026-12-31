/* depicts assets axonometrically and writes one hash and time per drawing: cmp.ts <out.tsv> <category/id[:stage[:progress]]> ... */
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, writeFileSync, existsSync } from "node:fs";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage", S = `${R}/🔨️modules`;
const [out, ...specs] = process.argv.slice(2) as [string, ...string[]];
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions, loadAxonometric } = await import(`${S}/🎨️depiction/🟦️.ts`);
const { svgMarkup } = await import(`${S}/📤️export/🖼️svg/🟦️.ts`);
await loadAxonometric();
const views = ["light-solid", "light-line", "dark-solid", "light-solid", "forces", "dark-line", "light-solid", "thermal", "moments"];
const dir = `${out}.svg`; mkdirSync(dir, { recursive: true });
for (const [n, spec] of specs.entries()) {
  const [path, stage, progress, viewName] = spec.split(":") as [string, string?, string?, string?];
  const [category, id] = path.split("/");
  const asset = JSON.parse(await Bun.file(`${R}/🗂️catalog/${category}/${id}/🔣️.json`).text()).asset;
  const denominator = asset.volumes?.["50"]?.status === "authored" ? 50 : Number(Object.keys(asset.volumes).find((k) => asset.volumes[k].status === "authored"));
  const made = stage ? seasonedAsset(asset, JSON.parse(await Bun.file(`${R}/🗂️catalog/${category}/${id}/🍂️season/🔣️.json`).text()).season, { stage, progress: Number(progress ?? 0.5), snow: 0, drought: 0, frost: 0 }) : asset;
  const selector = { kind: "scale", scale: { denominator } } as const;
  const state = evaluate(made, { kind: "pose", pose: made.presentation.defaultPose }, selector);
  const view = viewName || "light-solid";
  let line: string;
  try {
    const options = defaultDepictionOptions("realistic", view, "en", denominator, "axonometric");
    const from = performance.now();
    const scene = depict(state, { ...options, representation: selector, profile: { ...options.profile, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } });
    const ms = Math.round(performance.now() - from);
    const svg = svgMarkup(scene);
    writeFileSync(`${dir}/${path.replace("/", "_")}_${stage ?? ""}_${view}.svg`, svg);
    line = `${spec}\t${view}\t${createHash("sha1").update(svg).digest("hex")}\t${svg.length}\t${ms}\t${Math.round(process.memoryUsage().rss / 2 ** 20)}`;
  } catch (error) {
    line = `${spec}\t${view}\tERROR ${String((error as Error).message).slice(0, 120)}\t0\t0\t0`;
  }
  appendFileSync(out, line + "\n");
}
