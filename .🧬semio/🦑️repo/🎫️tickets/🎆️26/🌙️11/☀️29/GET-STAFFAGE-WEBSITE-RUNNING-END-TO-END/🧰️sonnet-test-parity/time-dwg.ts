import { readFileSync } from "node:fs";
import { configureDwg, writeDwg } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/🟦️.ts";
import { PROJECTIONS, modelSheet, resolveSheet, withNote } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { defaultDepictionOptions } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { catalogAssetsById } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
import { ensureDwgWasm } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";
import { readDwgBytes } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🖊️.ts";
const t = () => performance.now();
let a = t();
const assets = await catalogAssetsById(["standing-adult"]);
console.error("catalog", Math.round(t() - a)); a = t();
const asset = assets.get("standing-adult")!;
configureDwg({ wasm: readFileSync(ensureDwgWasm()) });
console.error("wasm", Math.round(t() - a));
for (const projection of PROJECTIONS) {
  a = t();
  const { view: _v, viewpoint: _p, scale: _s, representation: _r, ...rest } = defaultDepictionOptions("realistic", "light-line", "en", 100);
  const b = resolveSheet(asset, { kind: "pose", pose: "pointing" }, { kind: "scale", denominator: 100 }, "light-line", rest as never, projection, "en");
  const model = withNote(modelSheet(b.state, { projection, denominator: 100, language: "en", analysis: b.analysis, diagrams: [] }), "note", 100);
  console.error(projection, "model", Math.round(t() - a)); a = t();
  const bytes = await writeDwg(model);
  console.error(projection, "writeDwg", Math.round(t() - a), bytes.length); a = t();
  await readDwgBytes(bytes);
  console.error(projection, "readDwg", Math.round(t() - a));
}
