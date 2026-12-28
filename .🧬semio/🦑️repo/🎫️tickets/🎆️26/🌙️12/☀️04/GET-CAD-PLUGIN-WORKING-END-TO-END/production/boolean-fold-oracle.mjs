/** 🧩️ Compares native OpenCASCADE primitives and the exact STEP payloads across a disconnected Boolean fold. */
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { booleanUnionFixture, booleanUnionStepPayloads } from "./boolean-union-fixture.mjs";

const fixture = JSON.parse(readFileSync(new URL("./boolean-fold-fixture.json", import.meta.url), "utf8"));
const store = join(process.cwd(), ".cache/b/d/m/j");
const source = readdirSync(store).sort().map(hash => join(store, hash, "node_modules/brepjs-opencascade/src"))
  .find(path => existsSync(join(path, "brepjs_single.js")) && existsSync(join(path, "brepjs_single.wasm")));
assert.ok(source, "The repository's brepjs-opencascade cache is missing");
const { default: init } = await import(pathToFileURL(join(source, "brepjs_single.js")).href);
const oc = await init({ print: () => undefined, wasmBinary: readFileSync(join(source, "brepjs_single.wasm")) });
const progress = () => new oc.Message_ProgressRange_1();
const mm = values => values.map(value => value * 1000);
const box = ({ min, size }) => new oc.BRepPrimAPI_MakeBox_3(new oc.gp_Pnt_3(...mm(min)), ...mm(size)).Shape();

const imported = (await booleanUnionStepPayloads()).map(({ name, buffer }) => {
  const path = "/" + name;
  oc.FS.writeFile(path, buffer);
  const reader = new oc.STEPControl_Reader_1();
  assert.equal(reader.ReadFile_1(path), oc.IFSelect_ReturnStatus.IFSelect_RetDone);
  assert.equal(reader.TransferRoot(1, progress()), true);
  oc.FS.unlink(path);
  return reader.OneShape();
});

function volume(shape) {
  const props = new oc.GProp_GProps_1();
  oc.BRepGProp.VolumeProperties_1(shape, props, 1e-9, false);
  return Number((props.Mass() / 1e9).toPrecision(12));
}

function measure(shape) {
  const box = new oc.Bnd_Box();
  oc.BRepBndLib.AddOptimal(shape, box, false, false);
  const xyz = point => [point.X(), point.Y(), point.Z()].map(value => value / 1000);
  const { TopAbs_SOLID, TopAbs_SHAPE } = oc.TopAbs_ShapeEnum;
  const solids = new oc.TopExp_Explorer_2(shape, TopAbs_SOLID, TopAbs_SHAPE);
  const pieceVolumes = [];
  for (; solids.More(); solids.Next()) pieceVolumes.push(volume(solids.Current()));
  return { volume: volume(shape), bounds: [xyz(box.CornerMin()), xyz(box.CornerMax())], pieceVolumes: pieceVolumes.sort((a, b) => a - b) };
}

const far = box(fixture.separateCube);
for (const [mode, [first, overlapping]] of [["primitive", booleanUnionFixture.operands.map(box)], ["STEP", imported]]) {
  const disjoint = new oc.BRepAlgoAPI_Fuse_3(first, far, progress()).Shape();
  const results = {
    disjointFuse: disjoint,
    disjointThenOverlappingFuse: new oc.BRepAlgoAPI_Fuse_3(disjoint, overlapping, progress()).Shape(),
    intersection: new oc.BRepAlgoAPI_Common_3(first, overlapping, progress()).Shape(),
    difference: new oc.BRepAlgoAPI_Cut_3(first, overlapping, progress()).Shape(),
  };
  for (const { operation, ...expected } of fixture.cases) assert.deepEqual(measure(results[operation]), expected, `${mode}: ${operation}`);
  console.log(mode, fixture.cases.length, "verified cases");
}
