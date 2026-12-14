#!/usr/bin/env repo
/** 🔴️ Proves the turned-text check can fail: the same scene is written once as given and once as a writer would write it that drops the rotation (the rotation removed from the scene), and ezdxf reads both; `repo ./turned-text-red.ts <out dir>`. */
import { mkdirSync, writeFileSync } from "node:fs";
import { writeDxf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { modelScene } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";
const texts = [{ at: { x: 1.25, y: 2.5 }, heightM: 0.1, text: "2,5 m" }, { at: { x: 3.5, y: 0.75 }, heightM: 0.12, text: "9,8 m", rotationDeg: 90 }, { at: { x: -4.125, y: 6 }, heightM: 0.08, text: "3,2 m", rotationDeg: -30 }];
const scene = (items: typeof texts) => ({ ...modelScene(), layers: [{ name: "dimensions", aci: 7, lineweight: 25, polylines: [], texts: items }] });
const out = process.argv[2]!;
mkdirSync(out, { recursive: true });
writeFileSync(`${out}/with.dxf`, writeDxf(scene(texts)));
writeFileSync(`${out}/without.dxf`, writeDxf(scene(texts.map(({ rotationDeg, ...rest }) => rest))));
