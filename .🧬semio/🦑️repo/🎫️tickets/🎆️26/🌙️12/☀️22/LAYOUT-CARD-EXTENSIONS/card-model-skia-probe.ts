/** Asks whether Skia paints an SVG <image> from a data URL, by image size and href spelling. */
import { createCanvas, loadImage } from "@napi-rs/canvas";
import sharp from "sharp";
for (const side of [4, 64, 480]) {
  const png = (await sharp({ create: { width: side, height: side, channels: 4, background: "#ff0000ff" } }).png({ compressionLevel: 0 }).toBuffer()).toString("base64");
  for (const attribute of ["href", "xlink:href"]) {
    const image = await loadImage(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="8" height="8"><image width="8" height="8" ${attribute}="data:image/png;base64,${png}"/></svg>`));
    const context = createCanvas(8, 8).getContext("2d");
    context.drawImage(image, 0, 0);
    console.log(side, png.length, attribute, [...context.getImageData(4, 4, 1, 1).data].join());
  }
}
