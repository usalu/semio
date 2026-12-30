// 🔎️ pdf.js opens the same saved PDFs and libvips decodes the input files: bun validate-photos.mjs <directory>
// PNG samples must be equal; JPEG decoders may differ in chroma upsampling (the byte equality is validate-photos.py).
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";

const directory = process.argv[2];
let checked = 0;
for (const name of readdirSync(directory).filter((file) => file.endsWith(".pdf"))) {
  const stem = name.slice(0, -4);
  const document = await getDocument({ data: new Uint8Array(readFileSync(join(directory, name))), isOffscreenCanvasSupported: false, isImageDecoderSupported: false, maxImageSize: -1 }).promise;
  const page = await document.getPage(1);
  const list = await page.getOperatorList();
  const shown = [];
  for (let at = 0; at < list.fnArray.length; at++) {
    if (list.fnArray[at] !== OPS.paintImageXObject) continue;
    const id = list.argsArray[at][0];
    shown.push(await new Promise((resolve) => (id.startsWith("g_") ? page.commonObjs : page.objs).get(id, resolve)));
  }
  const inputs = [...readdirSync(directory).filter((file) => file.startsWith(`${stem}.`) && file.endsWith(".jpg")), ...(existsSync(join(directory, `${stem}.png`)) ? [`${stem}.png`] : [])];
  for (const input of inputs) {
    const { data, info } = await sharp(join(directory, input)).raw().toBuffer({ resolveWithObject: true });
    const matches = shown.some((image) => {
      if (!image?.data || image.width !== info.width || image.height !== info.height) return false;
      const channels = image.data.length / (image.width * image.height);
      let difference = 0;
      for (let pixel = 0; pixel < info.width * info.height; pixel++) {
        const transparent = info.channels === 4 && data[pixel * 4 + 3] === 0;
        for (let channel = 0; channel < 3; channel++) if (!transparent) difference += Math.abs(image.data[pixel * channels + channel] - data[pixel * info.channels + channel]);
        if (info.channels === 4 && channels === 4) difference += Math.abs(image.data[pixel * 4 + 3] - data[pixel * 4 + 3]);
      }
      return difference / (info.width * info.height * info.channels) < (input.endsWith(".png") ? 0.5 : 16);
    });
    if (!matches) throw new Error(`${name}: pdf.js shows no image equal to ${input}`);
    checked++;
  }
}
if (!checked) throw new Error("nothing to check");
console.log(`pdf.js: ${checked} images match libvips`);
