import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import sharp from "sharp";

const { originalIndexedPng: source } = JSON.parse(await readFile(process.argv[2], "utf8"));
const { data, info } = await sharp(Buffer.from(source.originalHex, "hex")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([info.width, info.height], [source.width, source.height]);
assert.deepEqual(Array.from(data), source.rgba);
console.log("Sharp decodes the retirement fixture dimensions and exact palette samples.");
