/** 🙈️ Blind test sheets: takes proof tiles, cuts the captions off, shuffles them with a fixed seed and writes numbered pictures; the key goes to a separate file. blind.mjs <tiles folder> <out folder> <per plant> */
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [tiles, out, per = "3"] = process.argv.slice(2);
let seed = Number(process.env.SEED ?? 20261230);
const random = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32);
const picks = readdirSync(tiles).flatMap((plant) => {
  const own = readdirSync(join(tiles, plant)).filter((file) => /^[a-z-]+-\d+\.png$/u.test(file));
  return own.map((file) => ({ file, at: random() })).sort((a, b) => a.at - b.at).slice(0, Number(per)).map(({ file }) => ({ plant, file, at: random() }));
}).sort((a, b) => a.at - b.at);
mkdirSync(out, { recursive: true });
const key = [];
for (const [i, { plant, file }] of picks.entries()) {
  const picture = sharp(join(tiles, plant, file));
  const { width, height } = await picture.metadata();
  await picture.extract({ left: 0, top: 0, width, height: height - 34 }).png().toFile(join(out, `${String(i + 1).padStart(3, "0")}.png`));
  key.push([i + 1, plant, file.replace(/-\d+\.png$/u, "")].join("\t"));
}
writeFileSync(join(out, "..", "blind-key.tsv"), `${key.join("\n")}\n`);
console.log(picks.length);
