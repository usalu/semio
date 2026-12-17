import {largeRaster} from "./large-raster-browser.mjs";
import sharp from "sharp";
import {join} from "node:path";
const out=join(import.meta.dir,"🗑️generated","jpeg-paged");
const {buffer}=await largeRaster("jpeg");
await Bun.write(join(out,"browser.jpg"),buffer);
await Bun.write(join(out,"browser.rgba"),await sharp(buffer).ensureAlpha().raw().toBuffer());
console.log("browser JPEG",buffer.length);
