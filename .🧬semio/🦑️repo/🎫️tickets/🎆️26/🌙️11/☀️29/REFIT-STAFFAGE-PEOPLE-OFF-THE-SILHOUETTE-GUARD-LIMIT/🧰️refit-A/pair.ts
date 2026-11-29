/** 🖼️ The before and after sheets of a person side by side, one PNG per scale, for the eye: pair.ts <folder of look.sh> writes `<folder>/pair-<scale>.png` (sharp, a tool of the ticket). */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";

const folder = process.argv[2]!;
for (const name of readdirSync(join(folder, "before")).filter((f) => f.endsWith(".png"))) {
  const scale = /1-(\d+)\.png$/u.exec(name)![1];
  const sides = await Promise.all(["before", "after"].map(async (tag) => {
    const image = sharp(join(folder, tag, name));
    const { width, height } = await image.metadata();
    const crop = { left: 0, top: Math.round(height! * 0.03), width: width!, height: Math.round(height! * 0.72) };
    return image.extract(crop).resize({ height: 1100 }).png().toBuffer({ resolveWithObject: true });
  }));
  await sharp({ create: { width: sides[0]!.info.width + sides[1]!.info.width, height: 1100, channels: 3, background: "#ffffff" } }).composite([{ input: sides[0]!.data, left: 0, top: 0 }, { input: sides[1]!.data, left: sides[0]!.info.width, top: 0 }]).png().toFile(join(folder, `pair-${scale}.png`));
  console.log(join(folder, `pair-${scale}.png`));
}
