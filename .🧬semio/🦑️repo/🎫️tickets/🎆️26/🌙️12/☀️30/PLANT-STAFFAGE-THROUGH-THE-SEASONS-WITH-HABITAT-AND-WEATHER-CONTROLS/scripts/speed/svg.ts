/** 🖼️ The SVG of the three planar views of a sample of assets and seasons, one line of digest each. */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { depict, defaultDepictionOptions } = await import(`${S}/🔨️modules/🎨️depiction/🟦️.ts`);
const { writeSvg } = await import(`${S}/🔨️modules/📤️export/🖼️svg/🟦️.ts`);
const out: string[] = [];
for (const category of readdirSync(`${S}/🗂️catalog`)) {
  const folder = `${S}/🗂️catalog/${category}`;
  if (category.includes(".")) continue;
  for (const id of readdirSync(folder).filter((id) => existsSync(`${folder}/${id}/🔣️.json`)).slice(0, 8)) {
    const asset = JSON.parse(readFileSync(`${folder}/${id}/🔣️.json`, "utf8")).asset;
    if (asset?.representations?.["50"]?.status !== "authored") continue;
    const selector = { kind: "scale", scale: { denominator: 50 } } as const;
    for (const viewpoint of ["elevation", "front", "plan"] as const) {
      try {
        const options = { ...defaultDepictionOptions("realistic", "light-solid", "en", 50, viewpoint), representation: selector };
        const screen = { ...options, profile: { ...options.profile, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } };
        const svg = writeSvg(depict(evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector), screen));
        out.push(`${category}/${id} ${viewpoint} ${createHash("sha256").update(svg.replace(/sha256:[0-9a-f]{64}/gu, "")).digest("hex").slice(0, 16)}`);
      } catch (error) {
        out.push(`${category}/${id} ${viewpoint} error ${(error as Error).message.slice(0, 60)}`);
      }
    }
  }
}
writeFileSync(process.argv[2]!, out.join("\n"));
console.log(out.length, "drawings");
