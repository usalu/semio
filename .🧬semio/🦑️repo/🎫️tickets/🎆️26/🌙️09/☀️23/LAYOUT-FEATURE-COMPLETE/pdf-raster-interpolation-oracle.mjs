import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import sharp from "sharp";
import { createCanvas, ImageData } from "@napi-rs/canvas";

const [encoder, fixturePath, control] = process.argv.slice(2);
const source = await readFile(encoder, "utf8");
const { sourceWidth, sourceHeight, width, height, rgba, rows, minimumIntermediateLevels } =
  JSON.parse(await readFile(fixturePath, "utf8"));

function imageStream(samples, space) {
  const pattern = new RegExp(`<< /Type /XObject /Subtype /Image [^"\\n]+ /ColorSpace /${space} [^"\\n]+? >>`, "u");
  let dictionary = source.match(pattern)?.[0];
  assert.ok(dictionary, `missing PDF ${space} source dictionary`);
  if (control === space || control === "all") dictionary = dictionary.replace(" /Interpolate true", "");
  return stream(dictionary.replace("{}", sourceWidth).replace("{}", sourceHeight).replace("{} 0 R", "6 0 R").replace("{len}", samples.length), Buffer.from(samples));
}

const ascii = value => Buffer.from(value, "ascii");
const stream = (dictionary, bytes) =>
  Buffer.concat([ascii(dictionary + "\nstream\n"), bytes, ascii("\nendstream")]);
const placed = ascii(`q ${width} 0 0 ${height} 0 0 cm /Raster Do Q`);
const objects = [
  ascii("<< /Type /Catalog /Pages 2 0 R >>"),
  ascii("<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
  ascii(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << /XObject << /Raster 5 0 R >> >> /Contents 4 0 R >>`),
  stream(`<< /Length ${placed.length} >>`, placed),
  imageStream(rgba.flatMap(pixel => pixel.slice(0, 3)), "DeviceRGB"),
  imageStream(rgba.map(pixel => pixel[3]), "DeviceGray"),
];
const slices = [ascii("%PDF-1.7\n")];
let length = slices[0].length;
const offsets = objects.map((object, i) => {
  const offset = length;
  const enclosed = Buffer.concat([ascii(`${i + 1} 0 obj\n`), object, ascii("\nendobj\n")]);
  slices.push(enclosed);
  length += enclosed.length;
  return String(offset).padStart(10, "0") + " 00000 n \n";
});
slices.push(ascii(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));

const raster = await sharp(Buffer.from(rgba.flat()), { raw: { width: sourceWidth, height: sourceHeight, channels: 4 } }).png().toBuffer();
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="100%" height="100%" fill="white"/><image width="${width}" height="${height}" preserveAspectRatio="none" href="data:image/png;base64,${raster.toString("base64")}"/></svg>`;
const svgPixels = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();


const poppler = spawnSync("pdftoppm", ["-r", "72", "-singlefile", "-png", "-"], { input: Buffer.concat(slices) });
assert.ifError(poppler.error);
assert.equal(poppler.status, 0, poppler.stderr.toString());
const pdfPixels = await sharp(poppler.stdout).ensureAlpha().raw().toBuffer();
const input = createCanvas(sourceWidth, sourceHeight);
input.getContext("2d").putImageData(new ImageData(Uint8ClampedArray.from(rgba.flat()), sourceWidth, sourceHeight), 0, 0);
const canvas = createCanvas(width, height);
const context = canvas.getContext("2d");
context.fillStyle = "white";
context.fillRect(0, 0, width, height);
context.drawImage(input, 0, 0, width, height);
const pngPixels = await sharp(canvas.toBuffer("image/png")).ensureAlpha().raw().toBuffer();

const rgbIntermediate = ([r, , b]) => r > 16 && b > 16;
const alphaIntermediate = ([r, g, b]) => r === g && r === b && r > 16 && r < 239;
for (const [format, bytes] of [["SVG", svgPixels], ["PNG", pngPixels], ["PDF", pdfPixels]]) {
  for (const [plane, isIntermediate] of [["color", rgbIntermediate], ["alpha", alphaIntermediate]]) {
    const row = Array.from({ length: width }, (_, x) => {
      const first = (rows[plane] * width + x) * 4;
      return [...bytes.subarray(first, first + 3)];
    });
    const levels = new Set(row.filter(isIntermediate).map(pixel => pixel.join(",")));
    console.log(`${format} ${plane}: ${levels.size} intermediate levels`);
    assert.ok(levels.size >= minimumIntermediateLevels, `${format} ${plane} defaults to nearest-neighbor sampling`);
  }
}
