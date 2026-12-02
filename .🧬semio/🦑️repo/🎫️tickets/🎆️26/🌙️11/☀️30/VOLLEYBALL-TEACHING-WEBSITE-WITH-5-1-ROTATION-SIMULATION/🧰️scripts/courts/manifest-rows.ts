/** 🗂️ Adds or replaces the manifest rows of `volleyball-court` and `beach-volleyball-court` from their catalog documents: one textual read-modify-write of only these two rows that leaves every other byte of the manifest as it is, written through a rename.
 *
 * `repo tools exec bun -- <this file>`
 *
 * @see ./lib.ts */
import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { STAFFAGE, type Json } from "./lib.ts";

const IDS = ["volleyball-court", "beach-volleyball-court"];
const DISTINCTION: Record<string, { en: string; de: string }> = {
  "volleyball-court": {
    en: "The FIVB indoor playing area: the 18 x 9 m court in a 31 x 19 m free zone on a 40 mm area-elastic synthetic sports floor in two colours, every 50 mm line with the dashed attack-line extensions, service marks and coach restriction lines, and anchors for corners, centre and attack lines and the post sleeves.",
    de: "Die FIVB-Hallenspielfläche: das Feld 18 x 9 m in einer Freizone von 31 x 19 m auf einem 40 mm flächenelastischen Kunststoff-Sportboden in zwei Farben, jede 50-mm-Linie mit den gestrichelten Verlängerungen der Angriffslinien, Aufschlagmarken und Coachlinien, und Anker für Ecken, Mittel- und Angriffslinien und die Pfostenhülsen.",
  },
  "beach-volleyball-court": {
    en: "The FIVB beach playing area: the 16 x 8 m court of four 50 mm boundary tapes anchored at the corners in a 26 x 18 m bed of quartz sand 0.40 m deep, with footprints and wind ripples at 1:50, the states raked, played and settled, and anchors for corners, net axis and post positions.",
    de: "Die FIVB-Beachspielfläche: das Feld 16 x 8 m aus vier an den Ecken verankerten 50-mm-Begrenzungsbändern in einem 26 x 18 m großen, 0,40 m tiefen Quarzsandbett, mit Fußabdrücken und Windrippeln bei 1:50, den Zuständen geharkt, bespielt und gesetzt und Ankern für Ecken, Netzachse und Pfostenpositionen.",
  },
};
const row = (id: string): Json => {
  const asset = (JSON.parse(readFileSync(resolve(STAFFAGE, "🗂️catalog/🪑️objects", id, "🔣️.json"), "utf8")) as { asset: Record<string, any> }).asset;
  return {
    id, category: asset.category, styles: ["realistic"], title: asset.title, heightM: asset.dimensions.heightM, widthM: asset.dimensions.widthM, powerW: 0,
    poses: asset.poses.filter((pose: Json) => pose.key !== true).map((pose: Json) => pose.id), clips: asset.clips.map((clip: Json) => clip.id),
    representations: Object.fromEntries(["50", "100", "200", "500"].map((scale) => [scale, asset.representations[scale].status])), symbols: asset.symbols.map((symbol: Json) => symbol.id),
    analytics: ["thermal", "structural"], exports: asset.exports, distinction: DISTINCTION[id], completion: asset.completion,
  };
};
const rows = IDS.map(row);
const path = resolve(STAFFAGE, "🗂️catalog/🔣️.json");
const text = readFileSync(path, "utf8");
const TAIL = "\n  ]\n}\n";
if (!text.endsWith(TAIL)) throw new Error("The manifest does not end with its entries array; refusing to edit it.");
const indent = (value: Json): string => JSON.stringify(value, null, 2).split("\n").map((line) => `    ${line}`).join("\n");
const without = IDS.reduce((kept, id) => {
  const start = kept.indexOf(`,\n    {\n      "id": "${id}",`);
  if (start < 0) return kept;
  const end = kept.indexOf("\n    }", start) + "\n    }".length;
  return kept.slice(0, start) + kept.slice(end);
}, text.slice(0, -TAIL.length));
const next = `${without},\n${rows.map(indent).join(",\n")}${TAIL}`;
const manifest = JSON.parse(next) as { entries: Json[] };
if (new Set(manifest.entries.map((entry) => entry.id)).size !== manifest.entries.length) throw new Error("Duplicate manifest ids after the edit.");
writeFileSync(`${path}.courts.tmp`, next);
renameSync(`${path}.courts.tmp`, path);
console.log(`${manifest.entries.length} entries`);
