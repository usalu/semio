/** 🖼️ Rasterises SVG files to PNG of a given width with sharp: `node png.mjs <width> <svg…>`. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
const require = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/");
const sharp = require("sharp");
const [width, ...files] = process.argv.slice(2);
for (const file of files) await sharp(readFileSync(file), { density: 200, limitInputPixels: false }).resize({ width: Number(width) }).flatten({ background: "#ffffff" }).png().toFile(file.replace(/\.svg$/, ".png"));
