/** 🧊️ Renders the standard views of a house candidate (elevation, front, plan, axonometric) through the product's own `depictAsync`, one PNG of four panels per scale and view: `bun views.ts <slug> <scale,…> <view,…>`.
 * Output: `../🗑️generated/fable-corner-twin/<slug>.s<scale>.views.<view>.png`.
 * @see ../../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/assets — the candidates */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../node_modules/sharp";

import { defaultDepictionOptions, depictAsync } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [slug, scales, views] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "../../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/assets", slug!, "🔣️.json"), "utf8")).asset;
const out = join(import.meta.dir, "../🗑️generated/fable-corner-twin");
mkdirSync(out, { recursive: true });
for (const scale of scales!.split(",").map(Number))
  for (const view of views!.split(",")) {
    const selector = { kind: "scale", scale: { denominator: scale } };
    const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose } as never, selector as never);
    const parts: { input: Buffer; left: number; top: number }[] = [];
    for (const [n, viewpoint] of ["elevation", "front", "plan", "axonometric"].entries()) {
      const options = defaultDepictionOptions("realistic", view as never, "en", scale, viewpoint as never) as Record<string, any>;
      const svg = writeSvg(await depictAsync(state, { ...options, representation: selector, annotations: { ...options.annotations, legend: false } } as never, {} as never));
      parts.push({ input: await sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(1500, 1100, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer(), left: (n % 2) * 1500, top: Math.floor(n / 2) * 1100 });
    }
    const path = join(out, `${slug}.s${scale}.views.${view}.png`);
    await sharp({ create: { width: 3000, height: 2200, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(path);
    console.log(path);
  }
