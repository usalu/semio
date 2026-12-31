/** 🩻️ Rules and print suitability of one asset file without the pipeline: `node validate.ts <asset id>` prints every issue of `validateAsset` and, per authored scale, the suitability under the default print profile.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts — the rules */
import { readFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { validateAsset } = await import(`${S}/🔨️modules/🗂️catalog/🟦️.ts`);
const { measureSuitability, DEFAULT_PRINT_PROFILE, PRINT_PROFILES } = await import(`${S}/🔨️modules/🖨️representation/🟦️.ts`);
const asset = JSON.parse(readFileSync(`${S}/🗂️catalog/🌳️vegetation/${process.argv[2]}/🔣️.json`, "utf8")).asset;
const issues = validateAsset(asset);
console.log("issues:", issues.length);
for (const issue of issues) console.log(JSON.stringify(issue).slice(0, 400));
const profile = typeof DEFAULT_PRINT_PROFILE === "string" ? (PRINT_PROFILES[DEFAULT_PRINT_PROFILE] ?? Object.values(PRINT_PROFILES)[0]) : DEFAULT_PRINT_PROFILE;
for (const [scale, representation] of Object.entries(asset.representations) as [string, { status: string }][]) if (representation.status === "authored") { const { profile: _, ...verdict } = measureSuitability(asset, representation, Number(scale), profile); console.log(scale, JSON.stringify(verdict).slice(0, 900)); };
