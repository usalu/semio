// 🔮️ Reads export.dxf with its own group-code parser (no code shared with the writer), draws its SOLIDs, POLYLINEs and
// CIRCLEs `y`-up as a CAD viewer shows them ($EXTMAX is the top of the page), and compares the picture with the
// reference SVG of the card laws, per card. A file written `y`-down renders upside down and fails. Not a third-party reader.
// Usage: node card-dxf-oracle.mjs <folder written by the engine export `cards` test>
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const { createCanvas } = require("@napi-rs/canvas");

const folder = process.argv[2];
const lines = (await readFile(path.join(folder, "export.dxf"), "utf8")).split(/\r?\n/).map((line) => line.trim());
const entities = [];
let section = "";
let entity;
for (let index = 0; index + 1 < lines.length; index += 2) {
  const [code, value] = [Number(lines[index]), lines[index + 1]];
  if (code === 2 && lines[index - 1] === "SECTION") section = value;
  if (section !== "ENTITIES") continue;
  if (code === 0) {
    if (value === "VERTEX") entity.vertices.push((entity.vertex = {}));
    else if (value === "SEQEND") entity.vertex = undefined;
    else if (value !== "ENDSEC" && value !== "EOF") entities.push((entity = { type: value, vertices: [] }));
  } else if (entity) (entity.vertex ?? entity)[code] = value;
}

const aci = (index) => {
  const base = ["#ff0000", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ff00ff", "#000000", "#808080", "#c0c0c0"];
  if (index < 10) return base[index - 1];
  if (index >= 250) return `rgb(${Array(3).fill([51, 91, 132, 173, 214, 255][index - 250])})`;
  const hue = (Math.floor(index / 10) - 1) * 15;
  const value = [255, 165, 127, 76, 38][Math.floor((index % 10) / 2)];
  const low = index % 2 ? value / 2 : 0;
  return `rgb(${[5, 3, 1].map((n) => {
    const k = (n + hue / 60) % 6;
    return Math.floor(value - (value - low) * Math.max(0, Math.min(1, k, 4 - k)));
  })})`;
};

const reference = await sharp(path.join(folder, "host-reference.svg")).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });
const { width, height } = reference.info;
const canvas = createCanvas(width, height);
const context = canvas.getContext("2d");
context.fillStyle = "#ffffff";
context.fillRect(0, 0, width, height);
const maximum = lines.indexOf("$EXTMAX");
if (maximum < 0) throw new Error("export.dxf records no $EXTMAX");
const top = Number(lines[maximum + 4]);
context.setTransform(1, 0, 0, -1, 0, top);
for (const shape of entities) {
  const color = aci(Number(shape[62] ?? 7));
  context.beginPath();
  if (shape.type === "SOLID") {
    for (const corner of [0, 1, 3, 2]) context.lineTo(Number(shape[10 + corner]), Number(shape[20 + corner]));
    context.closePath();
    context.fillStyle = color;
    context.fill();
    continue;
  }
  if (shape.type === "POLYLINE") {
    for (const vertex of shape.vertices) context.lineTo(Number(vertex[10]), Number(vertex[20]));
    if (Number(shape[70] ?? 0) & 1) context.closePath();
  } else if (shape.type === "CIRCLE") context.arc(Number(shape[10]), Number(shape[20]), Number(shape[40]), 0, 2 * Math.PI);
  else continue;
  context.strokeStyle = color;
  context.lineWidth = shape.type === "POLYLINE" && Number(shape[40]) > 0 ? Number(shape[40]) : 0.5;
  context.stroke();
}
await writeFile(path.join(folder, "dxf-render.png"), canvas.toBuffer("image/png"));

const pixels = context.getImageData(0, 0, width, height).data.filter((_, index) => index % 4 !== 3);
const difference = ([left, top, right, bottom]) => {
  let sum = 0;
  let count = 0;
  for (let y = top; y < Math.min(bottom, height); y += 1) {
    for (let index = (y * width + left) * 3; index < (y * width + Math.min(right, width)) * 3; index += 1) {
      sum += Math.abs(pixels[index] - reference.data[index]);
      count += 1;
    }
  }
  return sum / count / 255;
};

const tally = (key) => Object.entries(entities.reduce((counts, shape) => ({ ...counts, [key(shape)]: (counts[key(shape)] ?? 0) + 1 }), {}));
console.log("entities", JSON.stringify(tally((shape) => shape.type)));
console.log("layers", JSON.stringify(tally((shape) => shape[8])));
console.log("colours", JSON.stringify(tally((shape) => shape[62] ?? "bylayer")));
console.log(`export.dxf: mean difference ${difference([0, 0, width, height]).toFixed(5)}`);
for (const card of JSON.parse(await readFile(path.join(folder, "cards.json"), "utf8"))) console.log(`  ${card.id} (${card.kind}): ${difference(card.box).toFixed(5)}`);
const mirrored = pixels.map((_, index) => pixels[(height - 1 - Math.floor(index / (width * 3))) * width * 3 + (index % (width * 3))]);
const upsideDown = mirrored.reduce((sum, value, index) => sum + Math.abs(value - reference.data[index]), 0) / mirrored.length / 255;
console.log(`export.dxf upside down: ${upsideDown.toFixed(5)}`);
process.exit(difference([0, 0, width, height]) < upsideDown / 2 ? 0 : 1);
