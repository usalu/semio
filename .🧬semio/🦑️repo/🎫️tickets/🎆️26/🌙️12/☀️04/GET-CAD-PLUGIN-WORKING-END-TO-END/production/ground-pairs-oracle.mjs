/** 🧊️ Adds OpenCASCADE's volume and area of union, difference and intersection to every case: `node ground-pairs-oracle.mjs IN OUT`. */
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "CLAUDE.md"))) root = dirname(root);
const store = join(root, ".cache/b/d/m/j");
const source = readdirSync(store).map((hash) => join(store, hash, "node_modules/brepjs-opencascade/src")).find((path) => existsSync(join(path, "brepjs_single.js")));
const { default: init } = await import(pathToFileURL(join(source, "brepjs_single.js")).href);
const oc = await init({ wasmBinary: readFileSync(join(source, "brepjs_single.wasm")) });
const make = (name, ...args) => {
  for (const suffix of ["", "_1", "_2", "_3", "_4", "_5"]) {
    const type = oc[name + suffix];
    if (!type) continue;
    try { return new type(...args); } catch (error) { if (!/invalid number of parameters|no accessible constructor|Cannot|Expected/.test(String(error))) throw error; }
  }
  throw new Error(`no constructor of ${name} takes ${args.length}`);
};
const moved = (shape, [x, y, z], turn = 0) => {
  const rotation = make("gp_Trsf");
  rotation.SetRotation_1(make("gp_Ax1", make("gp_Pnt", 0, 0, 0), make("gp_Dir", 0, 0, 1)), (turn * Math.PI) / 180);
  const translation = make("gp_Trsf");
  translation.SetTranslation_1(make("gp_Vec", x, y, z));
  translation.Multiply(rotation);
  return new (oc.BRepBuilderAPI_Transform_2 ?? oc.BRepBuilderAPI_Transform)(shape, translation, true, false).Shape();
};
const solid = (spec) => {
  if (spec.kind === "box") return moved(make("BRepPrimAPI_MakeBox", ...spec.size).Shape(), spec.min);
  if (spec.kind === "cylinder") return moved(make("BRepPrimAPI_MakeCylinder", spec.radius, spec.height).Shape(), spec.base);
  if (spec.kind === "cone") return moved(make("BRepPrimAPI_MakeCone", spec.radius, 0, spec.height).Shape(), spec.base);
  if (spec.kind === "sphere") return moved(make("BRepPrimAPI_MakeSphere", spec.radius).Shape(), spec.centre, spec.turnDegrees);
  return moved(make("BRepPrimAPI_MakeTorus", spec.major, spec.minor).Shape(), spec.centre);
};
const measure = (shape) => {
  const volume = make("GProp_GProps");
  oc.BRepGProp.VolumeProperties_1(shape, volume, 1e-9, false);
  const area = make("GProp_GProps");
  oc.BRepGProp.SurfaceProperties_2(shape, area, 1e-9, false);
  return { volume: Number(volume.Mass().toPrecision(10)), area: Number(area.Mass().toPrecision(10)) };
};
const combine = (name, a, b) => {
  const operation = make(name, a, b, make("Message_ProgressRange"));
  return measure(operation.Shape());
};
const [input, output] = process.argv.slice(2);
const fixture = JSON.parse(readFileSync(input, "utf8"));
for (const row of fixture.cases) {
  const a = solid(row.a), b = solid(row.b);
  const fuse = combine("BRepAlgoAPI_Fuse", a, b), cut = combine("BRepAlgoAPI_Cut", a, b), intersect = combine("BRepAlgoAPI_Common", a, b);
  Object.assign(row, { fuse, cut, intersect: intersect.volume > 1e-9 ? intersect : null });
  if (!(cut.volume > 1e-9)) row.cut = null;
  const [va, vb] = [measure(a).volume, measure(b).volume];
  const law = va + vb - fuse.volume - (intersect.volume || 0);
  if (Math.abs(law) > 1e-6 * (va + vb)) console.log("oracle law broken", row.id, law);
}
writeFileSync(output, JSON.stringify(fixture, null, 1) + "\n");
console.log(fixture.cases.length, "cases");
