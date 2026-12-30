/** 🗞️ Sheets B and C of a plant one above the other, reduced: `node both.mjs <asset> [width]` → 🗑️generated/f04/<asset>-BC.png */
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const sharp = createRequire("/Users/ueli/Documents/semio/package.json")("sharp");
const G = join(dirname(fileURLToPath(import.meta.url)), "../../🗑️generated");
const [asset, width = "1700"] = process.argv.slice(2);
const parts = await Promise.all(["B", "C"].map((letter) => sharp(join(G, "proof", `${asset}-${letter}.png`)).resize({ width: +width }).png().toBuffer({ resolveWithObject: true })));
await sharp({ create: { width: +width, height: parts[0].info.height + parts[1].info.height, channels: 3, background: "#ffffff" } }).composite([{ input: parts[0].data, left: 0, top: 0 }, { input: parts[1].data, left: 0, top: parts[0].info.height }]).png().toFile(join(G, "f04", `${asset}-BC.png`));
