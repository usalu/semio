/** 🖼️ Rasterises SVG files to PNG at a width with sharp, on white. bun png.ts <width> <svg...> */
import sharp from "../../../../../../../../../node_modules/sharp/lib/index.js";
const [w, ...files] = process.argv.slice(2);
for (const f of files) { const out = f.replace(/\.svg$/, ".png"); await sharp(f, { density: 300 }).resize({ width: Number(w) }).flatten({ background: "#ffffff" }).png().toFile(out); console.log(out); }
