/** 🖼️ Renders drawings of any house document to PNG files: `bun render-file.ts <document json> <out folder> <en|de> <scale> <drawing ids|all> [left,top,width,height]`, one file `<lang>.s<scale>.<drawing>.png` per drawing; the optional fractions crop the sheet.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [file, out, language, scaleText, what, cropText] = process.argv.slice(2);
const scale = Number(scaleText);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
mkdirSync(out!, { recursive: true });
const ids = what === "all" ? (asset.representations[String(scale)].drawings as { id: string }[]).map((drawing) => drawing.id) : what!.split(",");
const base = defaultDepictionOptions("realistic" as never, "light-line" as never, language as never, scale, "elevation" as never) as Record<string, unknown>;
const options = { ...base, annotations: { ...(base.annotations as object), legend: false } };
for (const id of ids) {
  let svg = writeSvg(depictDrawing(asset as never, scale, id, options as never));
  const crop = cropText?.split(",").map(Number);
  if (crop !== undefined) {
    const box = /viewBox="([^"]+)"/.exec(svg)![1]!.split(/[ ,]+/).map(Number);
    const view = [box[0]! + crop[0]! * box[2]!, box[1]! + crop[1]! * box[3]!, crop[2]! * box[2]!, crop[3]! * box[3]!];
    const head = /<svg[^>]*>/.exec(svg)![0];
    svg = svg.replace(head, head.replace(/viewBox="[^"]+"/, `viewBox="${view.join(" ")}"`).replace(/ width="[^"]+"/, ' width="1900"').replace(/ height="[^"]+"/, ` height="${Math.round((1900 * view[3]!) / view[2]!)}"`));
  }
  const path = join(out!, `${language}.s${scale}.${id}.png`);
  await sharp(Buffer.from(svg), { density: crop === undefined ? 300 : 72, limitInputPixels: false }).resize(1900, 1400, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toFile(path);
  console.log(path);
}
