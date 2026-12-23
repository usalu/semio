/** 🔬️ Prints pixel colours of images at given points. */
import sharp from "sharp";
const [file, ...points] = process.argv.slice(2);
const { data, info } = await sharp(file).flatten({ background: "#ff00ff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
for (const point of points) {
  const [x, y] = point.split(",").map(Number);
  console.log(point, "#" + [0, 1, 2].map((c) => data[(y * info.width + x) * info.channels + c].toString(16).padStart(2, "0")).join(""));
}
