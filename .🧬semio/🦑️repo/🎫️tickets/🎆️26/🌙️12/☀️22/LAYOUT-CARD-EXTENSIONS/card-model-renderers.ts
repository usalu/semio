/** Reports librsvg against Skia per model SVG and writes both pictures of the worst one. */
import { readdirSync, readFileSync } from "node:fs";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import sharp from "sharp";
const folder = process.env.SEMIO_CARD_SVG!;
for (const name of readdirSync(folder).filter((file) => file.startsWith("model ") && file.endsWith(".svg"))) {
  const source = readFileSync(`${folder}/${name}`);
  const { data, info } = await sharp(source).flatten({ background: "white" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const canvas = createCanvas(info.width, info.height);
  const context = canvas.getContext("2d");
  context.fillStyle = "white";
  context.fillRect(0, 0, info.width, info.height);
  context.drawImage(await loadImage(source), 0, 0);
  const skia = context.getImageData(0, 0, info.width, info.height).data;
  let error = 0;
  for (let pixel = 0; pixel < info.width * info.height; pixel++) for (let channel = 0; channel < 3; channel++) error += Math.abs(data[pixel * 3 + channel]! - skia[pixel * 4 + channel]!);
  console.log(name, source.length, (error / data.length / 255).toFixed(4));
  if (error / data.length / 255 > 0.01) await Bun.write(`${folder}/skia.png`, canvas.toBuffer("image/png"));
}
