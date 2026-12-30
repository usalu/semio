/** 🎞️ Sketches side by side: `node row.mjs <out.png> <tile px> <in.png…>`. */
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/package.json")("sharp");
const [out, side, ...files] = process.argv.slice(2);
const px = +side;
const tiles = await Promise.all(files.map((file) => sharp(file).resize(px, px).png().toBuffer()));
await sharp({ create: { width: px * tiles.length, height: px, channels: 3, background: "#ffffff" } }).composite(tiles.map((input, i) => ({ input, left: i * px, top: 0 }))).png().toFile(out);
