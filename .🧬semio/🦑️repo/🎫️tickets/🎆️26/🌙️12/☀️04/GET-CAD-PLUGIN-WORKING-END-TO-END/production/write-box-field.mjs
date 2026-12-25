/** 🧱️ Writes separate unit boxes (200 by default) on a grid as boxes<count>.obj and boxes<count>.step (STEP by OpenCASCADE, brepjs-opencascade WASM, node 24; its millimetres are the file's unit). usage: write-box-field.mjs <directory> [count] */
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const [directory, count = "200"] = process.argv.slice(2);
mkdirSync(directory, { recursive: true });
const origins = Array.from({ length: Number(count) }, (_, at) => [(at % 20) * 2, Math.floor(at / 20) * 2, 0]);
const corners = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]];
const quads = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];
writeFileSync(join(directory, `boxes${count}.obj`), origins.map((origin, at) => [`o box-${at + 1}`, ...corners.map(c => `v ${c.map((x, i) => x + origin[i]).join(" ")}`), ...quads.map(q => `f ${q.map(i => at * 8 + i + 1).join(" ")}`)].join("\n")).join("\n") + "\n");

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "CLAUDE.md"))) root = dirname(root);
const store = join(root, ".cache/b/d/m/j");
const source = readdirSync(store).map(hash => join(store, hash, "node_modules/brepjs-opencascade/src")).find(path => existsSync(join(path, "brepjs_single.js")));
const { default: init } = await import(pathToFileURL(join(source, "brepjs_single.js")).href);
const oc = await init({ wasmBinary: readFileSync(join(source, "brepjs_single.wasm")) });
const make = (name, ...args) => new (oc[`${name}_${args.length ? 2 : 1}`] ?? oc[name])(...args);
const writer = make("STEPControl_Writer");
for (const [x, y, z] of origins) {
  const low = new (oc.gp_Pnt_3 ?? oc.gp_Pnt)(x * 1000, y * 1000, z * 1000);
  const box = new (oc.BRepPrimAPI_MakeBox_3 ?? oc.BRepPrimAPI_MakeBox)(low, 1000, 1000, 1000);
  (writer.Transfer_1 ?? writer.Transfer).call(writer, box.Shape(), oc.STEPControl_StepModelType.STEPControl_AsIs, true, new (oc.Message_ProgressRange_1 ?? oc.Message_ProgressRange)());
}
writer.Write("/out.step");
writeFileSync(join(directory, `boxes${count}.step`), oc.FS.readFile("/out.step"));
