// 🧪️ The pixels inside the written SVGs agree with sharp's decoding of the same fixtures.
// Run after the Rust tests wrote their drawings: SEMIO_CARD_SVG=<folder> bun test <this file>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { test } from "bun:test";
import cases from "../🧫️fixtures/🔣️cases.json";

const folder = process.env.SEMIO_CARD_SVG;
const fixture = (name: string) => readFileSync(new URL(`../🧫️fixtures/${name}`, import.meta.url));
const decode = (input: Buffer | sharp.Sharp) => (Buffer.isBuffer(input) ? sharp(input) : input).toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });

async function embedded(name: string) {
  const match = /data:image\/png;base64,([^"]+)/.exec(readFileSync(`${folder}/image ${name}.svg`, "utf8"));
  assert.ok(match, name);
  return decode(Buffer.from(match[1]!, "base64"));
}

// 🟦️ Away from the fixtures' hard color edges, where 4:2:0 decoders are free to upsample chroma differently.
const flat = (index: number, width: number, height: number) => {
  const [x, y] = [Math.floor(index / 4) % width, Math.floor(index / 4 / width)];
  return Math.abs(x - (width - 1) / 2) > 3 && Math.abs(y - (height - 1) / 2) > 3 && x + y > 20;
};

function compare(name: string, own: Awaited<ReturnType<typeof decode>>, oracle: Awaited<ReturnType<typeof decode>>, mean: number, peak: number, counts = (_index: number) => true) {
  assert.deepEqual([own.info.width, own.info.height], [oracle.info.width, oracle.info.height], name);
  let sum = 0;
  let worst = 0;
  for (let index = 0; index < own.data.length; index++) {
    const difference = Math.abs(own.data[index]! - oracle.data[index]!);
    sum += difference;
    if (counts(index)) worst = Math.max(worst, difference);
  }
  console.log(`${name}: mean ${(sum / own.data.length).toFixed(3)}, peak ${worst}`);
  assert.ok(sum / own.data.length <= mean && worst <= peak, `${name}: mean ${sum / own.data.length}, peak ${worst}`);
}

test.skipIf(!folder)("decoded pixels agree with sharp", async () => {
  for (const name of Object.keys(cases).filter((key) => key.endsWith(" stretch") && !key.startsWith("alpha."))) {
    const asset = name.split(" ")[0]!;
    const own = await embedded(name);
    const oracle = await decode(sharp(fixture(asset)).rotate());
    if (asset === "subsampled.jpg") compare(name, own, oracle, 1.5, 8, (index) => flat(index, own.info.width, own.info.height));
    else if (asset.endsWith(".jpg")) compare(name, own, oracle, 0.5, 4);
    else compare(name, own, oracle, 0, 0);
  }
});

test.skipIf(!folder)("a reduced JPEG preview agrees with sharp's pixels averaged block by block", async () => {
  const own = await embedded("photo.jpg preview");
  const full = await decode(sharp(fixture("photo.jpg")));
  const factor = full.info.width / own.info.width;
  const data = Buffer.alloc(own.data.length, 255);
  for (let at = 0; at < data.length; at += 4) {
    const [left, top] = [((at / 4) % own.info.width) * factor, Math.floor(at / 4 / own.info.width) * factor];
    for (let channel = 0; channel < 3; channel++) {
      let sum = 0;
      for (let y = top; y < top + factor; y++) for (let x = left; x < left + factor; x++) sum += full.data[(y * full.info.width + x) * 4 + channel]!;
      data[at + channel] = Math.round(sum / factor / factor);
    }
  }
  compare("reduced preview", own, { data, info: own.info }, 3, 40);
});

test.skipIf(!folder)("crop, flip, opacity and grayscale agree with sharp", async () => {
  const source = () => sharp(fixture("alpha.png"));
  compare("alpha", await embedded("alpha.png stretch"), await decode(source()), 0, 0);
  compare("flipped keeps the stored pixels", await embedded("alpha.png flipped"), await decode(source()), 0, 0);
  compare("cropped", await embedded("alpha.png cropped"), await decode(source().extract({ left: 16, top: 12, width: 48, height: 36 })), 0, 0);
  const gray = await decode(source());
  for (let at = 0; at < gray.data.length; at += 4) gray.data.fill(Math.round(0.2126 * gray.data[at]! + 0.7152 * gray.data[at + 1]! + 0.0722 * gray.data[at + 2]!), at, at + 3);
  compare("gray", await embedded("alpha.png gray"), gray, 0, 1);
  const faded = await decode(source());
  for (let at = 3; at < faded.data.length; at += 4) faded.data[at] = Math.round(faded.data[at]! * 0.5);
  compare("faded", await embedded("alpha.png faded"), faded, 0, 0);
});
