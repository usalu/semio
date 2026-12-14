/** 🖼️ Renders the three standard views (side elevation, front, plan; light-line, default pose) of asset documents given as files to one PNG per scale with the product's own `depict`.
 * Usage: `repo tools exec bun -- draw-asset-file.ts <out folder> <label>=<asset json> ... -- <scale> ...`; writes `<label>.s<scale>.png`. */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "../../../../../../../../node_modules/sharp";
import { defaultDepictionOptions, depict } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const args = process.argv.slice(2);
const split = args.indexOf("--");
const [out, ...files] = args.slice(0, split);
mkdirSync(out!, { recursive: true });
for (const entry of files) {
  const [label, file] = entry.split("=");
  const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
  for (const scale of args.slice(split + 1).map(Number)) {
    const selector = { kind: "scale", scale: { denominator: scale } };
    const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose } as never, selector as never);
    const parts: { input: Buffer; left: number; top: number }[] = [];
    for (const [column, viewpoint] of ["elevation", "front", "plan"].entries()) {
      const options = defaultDepictionOptions("realistic", "light-line" as never, "en", scale as never, viewpoint as never) as Record<string, any>;
      const svg = writeSvg(depict(state, { ...options, representation: selector, annotations: { ...options.annotations, legend: false } } as never, {} as never));
      parts.push({ input: await sharp(Buffer.from(svg), { density: 300, limitInputPixels: false }).resize(1000, 900, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer(), left: column * 1000, top: 0 });
    }
    const path = join(out!, `${label}.s${scale}.png`);
    await sharp({ create: { width: 3000, height: 900, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(path);
    console.log(path);
  }
}
