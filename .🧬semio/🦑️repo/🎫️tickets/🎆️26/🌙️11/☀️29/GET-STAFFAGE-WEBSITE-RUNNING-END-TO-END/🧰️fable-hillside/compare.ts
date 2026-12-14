/** 🔬️ Compares the drawings of two house documents pixel by pixel: `bun compare.ts <candidate json> <published json> <out folder> <en|de> <scales, comma separated>` renders every drawing of both at 3800 × 2800 px, prints one line per drawing with the number of differing pixels and the box they lie in (fractions of the sheet), and writes `<lang>.s<scale>.<drawing>.{candidate,published}.png` for the drawings that differ.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [candidateFile, publishedFile, out, language, scalesText] = process.argv.slice(2);
const [W, H] = [3800, 2800];
const documents = [candidateFile!, publishedFile!].map((file) => JSON.parse(readFileSync(file, "utf8")).asset);
mkdirSync(out!, { recursive: true });
for (const scale of scalesText!.split(",").map(Number)) {
  const base = defaultDepictionOptions("realistic" as never, "light-line" as never, language as never, scale, "elevation" as never) as Record<string, unknown>;
  const options = { ...base, annotations: { ...(base.annotations as object), legend: scale === 200 } };
  for (const { id } of documents[0].representations[String(scale)].drawings as { id: string }[]) {
    const images = await Promise.all(documents.map((asset) => sharp(Buffer.from(writeSvg(depictDrawing(asset as never, scale, id, options as never))), { density: 300, limitInputPixels: false }).resize(W, H, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer()));
    let count = 0;
    let [x0, y0, x1, y1] = [W, H, 0, 0];
    for (let i = 0; i < W * H; i++) {
      if (Math.abs(images[0]![3 * i]! - images[1]![3 * i]!) + Math.abs(images[0]![3 * i + 1]! - images[1]![3 * i + 1]!) + Math.abs(images[0]![3 * i + 2]! - images[1]![3 * i + 2]!) < 48) continue;
      count++;
      const [x, y] = [i % W, Math.floor(i / W)];
      [x0, y0, x1, y1] = [Math.min(x0, x), Math.min(y0, y), Math.max(x1, x), Math.max(y1, y)];
    }
    console.log(`${language} 1:${scale} ${id} ${count}${count > 0 ? ` box ${(x0 / W).toFixed(3)},${(y0 / H).toFixed(3)} … ${(x1 / W).toFixed(3)},${(y1 / H).toFixed(3)}` : ""}`);
    if (count > 0) for (const [index, name] of ["candidate", "published"].entries()) await sharp(images[index]!, { raw: { width: W, height: H, channels: 3 } }).png().toFile(join(out!, `${language}.s${scale}.${id}.${name}.png`));
  }
}
