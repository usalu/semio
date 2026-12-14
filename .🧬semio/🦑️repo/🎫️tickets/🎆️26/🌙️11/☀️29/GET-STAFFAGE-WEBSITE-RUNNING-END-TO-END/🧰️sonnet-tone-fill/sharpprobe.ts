/** [DEBUG] Size sharp/librsvg gives the SVG of the small screen at several densities. */
import sharp from "sharp";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="45mm" height="35mm" viewBox="0 0 45 35"><rect width="45" height="35" fill="#f7f3e3"/></svg>`;
for (const density of [127, 254, 508, 1016]) {
  try { const m = await sharp(Buffer.from(svg), { density }).metadata(); console.log(density, m.width, m.height); } catch (e) { console.log(density, String(e)); }
}
const head = (await Bun.file(`${R}/🧪️tests/🎭️style-paint/🟦️.ts`).text()).includes("limitInputPixels");
console.log("sharp", sharp.versions, head);
