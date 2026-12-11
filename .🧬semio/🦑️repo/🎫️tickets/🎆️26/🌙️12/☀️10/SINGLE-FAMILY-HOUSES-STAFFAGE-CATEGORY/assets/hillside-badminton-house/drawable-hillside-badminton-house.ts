/** 🖨️ Asks the product whether every drawing of the set of the candidate document next to this file is printable: `bun drawable-hillside-badminton-house.ts [scale …]` prints one line per refused drawing with the violations of the print profile.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scales = process.argv.length > 2 ? process.argv.slice(2).map(Number) : [50, 100, 200, 500];
let refused = 0;
for (const scale of scales) for (const drawing of asset.representations[String(scale)].drawings as { id: string }[]) {
  try {
    depictDrawing(asset as never, scale, drawing.id, defaultDepictionOptions("realistic" as never, "light-line" as never, "en", scale, "elevation" as never) as never);
  } catch (error) {
    refused++;
    const e = error as { message: string; resolution?: { suitability?: { violations?: unknown } }; suitability?: { violations?: unknown } };
    console.log(`${scale} ${drawing.id}: ${JSON.stringify(e.suitability?.violations ?? e.resolution?.suitability?.violations ?? e.message).slice(0, 700)}`);
  }
}
console.log(`${refused} refused`);
