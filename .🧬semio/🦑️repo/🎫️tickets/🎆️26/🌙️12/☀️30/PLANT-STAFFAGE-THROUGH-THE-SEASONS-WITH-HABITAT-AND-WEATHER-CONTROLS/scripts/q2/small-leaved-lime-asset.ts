/** 🩹️ small-leaved-lime-asset.ts: gives three leaf outlines of the asset drawings the names of the foliage they depict. `lw5a-body`, `le1b-body` and `lw1a-body` are filled leaf shapes named after the limb bone they hang on; a drawing reads a shape whose id begins with the id of a solid as the view of that solid, so these three counted as bark of the limbs `lw5a`, `le1b`, `lw1a` and stayed as bark-grey blobs in every bare stage. They become `fol-w5-body`, `fol-e1-body`, `fol-w1-body` (as `fol-epi-w-body` is named). Nothing else changes; run again, it finds nothing to do.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/small-leaved-lime/🔣️.json — the asset */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { STAFFAGE } from "../kit/🟦️.ts";

const file = join(STAFFAGE, "🗂️catalog/🌳️vegetation/small-leaved-lime/🔣️.json");
const names: Readonly<Record<string, string>> = { "lw5a-body": "fol-w5-body", "le1b-body": "fol-e1-body", "lw1a-body": "fol-w1-body" };
let text = readFileSync(file, "utf8");
let changed = 0;
for (const [from, to] of Object.entries(names)) {
  if (text.includes(`"${to}"`)) continue;
  const parts = text.split(`"${from}"`);
  changed += parts.length - 1;
  text = parts.join(`"${to}"`);
}
JSON.parse(text);
if (changed > 0) writeFileSync(file, text);
console.log(`${changed} shape ids renamed`);
