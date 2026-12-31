/* why an elevation at 1:50 is unsuitable under the default print profile, plain node: suit.ts <asset> <stage> <progress> */
import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const [id, stage, progress] = process.argv.slice(2) as [string, string, string];
const { plantOf, seasonPath } = await import(`${S}/🍂️season/🩺️check/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🍂️season/🟦️.ts`);
const { resolveRepresentation } = await import(`${S}/🖨️representation/🟦️.ts`);
const { defaultDepictionOptions } = await import(`${S}/🎨️depiction/🟦️.ts`);
const asset = plantOf(id);
const options = defaultDepictionOptions("realistic", "light-solid", "en", 50, "elevation");
for (const [name, a] of [["authored", asset], ["seasoned", seasonedAsset(asset, JSON.parse(readFileSync(seasonPath(id), "utf8")).season, { stage, progress: Number(progress), snow: 0, drought: 0, frost: 0 })]] as const) {
  const r = resolveRepresentation(a, { denominator: 50 }, options.profile);
  console.log(name, r.kind, JSON.stringify(r.suitability?.issues ?? r.suitability?.violations ?? Object.fromEntries(Object.entries(r.suitability ?? {}).filter(([k]) => k !== "profile"))).slice(0, 900));
}
