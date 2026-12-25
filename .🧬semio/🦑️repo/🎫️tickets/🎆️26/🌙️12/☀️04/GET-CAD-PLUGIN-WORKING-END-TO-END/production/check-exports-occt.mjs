/** 🧊️ OpenCASCADE (brepjs-opencascade WASM, node 24) reads the CAD STEP and STL exports: `node check-exports-occt.mjs DIRECTORY`. OpenCASCADE works in millimetres, so metres must arrive ×1000. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "CLAUDE.md"))) root = dirname(root);
const store = join(root, ".cache/b/d/m/j");
const source = readdirSync(store).map((hash) => join(store, hash, "node_modules/brepjs-opencascade/src")).find((path) => existsSync(join(path, "brepjs_single.js")));
const { default: init } = await import(pathToFileURL(join(source, "brepjs_single.js")).href);
const oc = await init({ wasmBinary: readFileSync(join(source, "brepjs_single.wasm")) });
const make = (name) => new (oc[`${name}_1`] ?? oc[name])();
const [directory, file = "check.step"] = process.argv.slice(2);
oc.FS.writeFile("/in.step", readFileSync(resolve(directory, file)));
const reader = make("STEPControl_Reader");
const status = reader.ReadFile("/in.step");
reader.TransferRoots(make("Message_ProgressRange"));
const shape = reader.OneShape();
const solids = [];
for (const explorer = new (oc.TopExp_Explorer_2 ?? oc.TopExp_Explorer)(shape, oc.TopAbs_ShapeEnum.TopAbs_SOLID, oc.TopAbs_ShapeEnum.TopAbs_SHAPE); explorer.More(); explorer.Next()) solids.push(explorer.Current());
const failures = [];
const expect = (label, ok, seen) => {
  console.log(ok ? "ok  " : "FAIL", label, seen);
  if (!ok) failures.push(label);
};
const measure = (solid) => {
  const properties = make("GProp_GProps");
  oc.BRepGProp.VolumeProperties_1(solid, properties, false, false, false);
  const box = make("Bnd_Box");
  oc.BRepBndLib.AddOptimal(solid, box, false, false);
  const low = box.CornerMin();
  const high = box.CornerMax();
  let faces = 0;
  for (const explorer = new (oc.TopExp_Explorer_2 ?? oc.TopExp_Explorer)(solid, oc.TopAbs_ShapeEnum.TopAbs_FACE, oc.TopAbs_ShapeEnum.TopAbs_SHAPE); explorer.More(); explorer.Next()) faces += 1;
  return { volume: properties.Mass(), size: [high.X() - low.X(), high.Y() - low.Y(), high.Z() - low.Z()], faces };
};
expect("STEP is read", status === oc.IFSelect_ReturnStatus.IFSelect_RetDone, String(status?.value ?? status));
const measured = solids.map(measure);
console.log(JSON.stringify(measured));
if (file === "check.step") {
  const wanted = [
    { volume: 24e9, size: [2000, 3000, 4000], faces: 6 },
    { volume: 2e9 * Math.PI, size: [2000, 2000, 2000], faces: 3 },
  ];
  expect("two solids", measured.length === 2, measured.length);
  wanted.forEach((want, index) => {
    const seen = measured[index];
    expect(`solid ${index} volume ${want.volume.toExponential(4)} mm3`, !!seen && Math.abs(seen.volume - want.volume) <= 1e-6 * want.volume, seen?.volume);
    expect(`solid ${index} extent ${want.size} mm`, !!seen && want.size.every((value, axis) => Math.abs(seen.size[axis] - value) <= 1e-3), seen?.size);
    expect(`solid ${index} has ${want.faces} faces`, seen?.faces === want.faces, seen?.faces);
  });
}
process.exit(failures.length ? 1 : 0);
