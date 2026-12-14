#!/usr/bin/env repo
/** 🔬️ Writes the DWG and the DXF of one multiview sheet to a directory, to compare them in python; `repo ./dump-sheet.ts <dir>`. */
import { readFileSync, writeFileSync } from "node:fs";
import { configureDwg, writeDwg } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { writeDxf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📐️dxf/🟦️.ts";
import { PROJECTIONS, modelSheet, resolveSheet, withNote } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { defaultDepictionOptions } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { catalogAssetsById } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
import { ensureDwgWasm } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";
const assets = await catalogAssetsById(["standing-adult"]);
const asset = assets.get("standing-adult")!;
configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
const projection = PROJECTIONS[0]!;
const { view: _v, viewpoint: _p, scale: _s, representation: _r, ...rest } = defaultDepictionOptions("realistic", "light-line", "en", 100);
const b = resolveSheet(asset, { kind: "pose", pose: "pointing" }, { kind: "scale", denominator: 100 }, "light-line", rest as never, projection, "en");
const model = withNote(modelSheet(b.state, { projection, denominator: 100, language: "en", analysis: b.analysis, diagrams: [] }), "note", 100);
writeFileSync(process.argv[2] + "/a.dwg", await writeDwg(model));
writeFileSync(process.argv[2] + "/a.dxf", writeDxf(model, "note"));
