#!/usr/bin/env repo
/** 🖊️ Writes the three-text scene as DWG for probing what the ezdwg reader reports; `repo ./turned-dwg.ts <out dir>`. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { configureDwg, writeDwg } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { ensureDwgWasm, modelScene } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";
const texts = [{ at: { x: 1.25, y: 2.5 }, heightM: 0.1, text: "2,5 m" }, { at: { x: 3.5, y: 0.75 }, heightM: 0.12, text: "9,8 m", rotationDeg: 90 }, { at: { x: -4.125, y: 6 }, heightM: 0.08, text: "3,2 m", rotationDeg: -30 }];
configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
mkdirSync(process.argv[2]!, { recursive: true });
writeFileSync(`${process.argv[2]}/turned.dwg`, await writeDwg({ ...modelScene(), layers: [{ name: "dimensions", aci: 7, lineweight: 25, polylines: [], texts }] }));
for (const bad of [Number.NaN, Number.POSITIVE_INFINITY]) {
  try { await writeDwg({ ...modelScene(), layers: [{ name: "dimensions", aci: 7, lineweight: 25, polylines: [], texts: [{ ...texts[1]!, rotationDeg: bad }] }] }); console.log("accepted", bad); } catch (error) { console.log("refused", bad, String(error).slice(0, 200)); }
}
