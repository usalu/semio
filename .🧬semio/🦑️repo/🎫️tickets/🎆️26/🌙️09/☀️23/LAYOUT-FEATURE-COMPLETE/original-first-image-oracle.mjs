import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import sharp from "sharp";
import { XMLParser } from "fast-xml-parser";

const law = JSON.parse(await readFile(new URL("./original-first-image-fixture.json", import.meta.url), "utf8"));
const [w, h] = law.original;
const striping = Uint8Array.from({ length: w * h * 3 }, (_, at) =>
  Math.floor((Math.floor(at / 3) % w) / law.stripeWidth) % 2 * 255);
const original = await sharp(striping, { raw: { width: w, height: h, channels: 3 } }).png().toBuffer();
const proxy = await sharp(original).resize(...law.proxy, { kernel: "linear" }).png().toBuffer();
const [pageWidth, pageHeight] = law.pagePoints;

function spread(bytes, width, height, channels) {
  const values = Array.from({ length: width - 12 }, (_, x) => bytes[(Math.floor(height / 2) * width + x + 6) * channels]);
  return Math.max(...values) - Math.min(...values);
}

function pdfImage(samples, width, height) {
  const b = value => Buffer.from(value, "ascii");
  const stream = (dict, data) => Buffer.concat([b(`<< ${dict} /Length ${data.length} >>\nstream\n`), data, b("\nendstream")]);
  const content = b(`q ${pageWidth} 0 0 ${pageHeight} 0 0 cm /Placed Do Q`);
  const objects = [
    b("<< /Type /Catalog /Pages 2 0 R >>"),
    b("<< /Type /Pages /Count 1 /Kids [3 0 R] >>"),
    b(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pageWidth} ${pageHeight}] /Resources << /XObject << /Placed 5 0 R >> >> /Contents 4 0 R >>`),
    stream("", content),
    stream(`/Type /XObject /Subtype /Image /ColorSpace /DeviceRGB /Width ${width} /Height ${height} /BitsPerComponent 8 /Interpolate true`, samples),
  ];
  let length = 9;
  const bytes = [b("%PDF-1.7\n")];
  const offsets = objects.map((object, at) => {
    const offset = length;
    const block = Buffer.concat([b(`${at + 1} 0 obj\n`), object, b("\nendobj\n")]);
    length += block.length;
    bytes.push(block);
    return `${String(offset).padStart(10,"0")} 00000 n \n`;
  });
  bytes.push(b(`xref\n0 6\n0000000000 65535 f \n${offsets.join("")}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  return Buffer.concat(bytes);
}

const parser = new XMLParser({ignoreAttributes:false});
for (const mode of ["original", "proxy"]) {
  const source = mode === "original" ? original : proxy;
  const expectedSize = law[mode];
  const pdfPixels = expectedSize.map((side, index) => Math.min(side, law.pdfRaster[index]));
  const { data: samples, info: pdfSource } = await sharp(source).resize(...pdfPixels, { kernel: "linear" }).removeAlpha().toColourspace("srgb").raw().toBuffer({ resolveWithObject:true });
  assert.deepEqual([pdfSource.width, pdfSource.height, pdfSource.channels], [...pdfPixels, 3]);
  const pdf = pdfImage(samples, ...pdfPixels);
  const poppler = spawnSync("pdftoppm", ["-r", String(law.dpi), "-singlefile", "-png", "-"], { input: pdf });
  assert.ifError(poppler.error);
  assert.equal(poppler.status, 0, poppler.stderr.toString());

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${pageWidth}pt" height="${pageHeight}pt" viewBox="0 0 ${pageWidth} ${pageHeight}"><image width="${pageWidth}" height="${pageHeight}" href="data:image/png;base64,${source.toString("base64")}"/></svg>`;
  const embedded = parser.parse(svg).svg.image["@_href"].split(",")[1];
  const intrinsic = await sharp(Buffer.from(embedded,"base64")).metadata();
  assert.deepEqual([intrinsic.width, intrinsic.height], expectedSize);
  const png = await sharp(source).resize(...law.pageRaster, { kernel: "linear" }).png().toBuffer();
  const formats = [["PDF", sharp(poppler.stdout)], ["SVG", sharp(Buffer.from(svg), { density: law.dpi }).resize(...law.pageRaster, { kernel: "linear" })], ["PNG", sharp(png)]];
  for (const [format, raster] of formats) {
    const { data, info } = await raster.raw().toBuffer({ resolveWithObject:true });
    assert.deepEqual([info.width,info.height], law.pageRaster);
    const contrast = spread(data,info.width,info.height,info.channels);
    assert.ok(mode === "original" ? contrast >= law.rawContrastMinimum : contrast <= law.proxyContrastMaximum, `${format} ${mode} contrast ${contrast}`);
    console.log(`${format} ${mode}: source ${format === "PDF" ? pdfPixels.join("x") : expectedSize.join("x")}, row contrast ${contrast}`);
  }
}
