/** 🧊️ Generates and verifies the two named millimetre STEP inputs for the metre-scale Boolean Union witness. */
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const booleanUnionFixture = JSON.parse(readFileSync(new URL("./boolean-union-fixture.json", import.meta.url), "utf8"));

async function openCascade() {
  let root = dirname(fileURLToPath(import.meta.url));
  while (!existsSync(join(root, "CLAUDE.md"))) {
    assert.notEqual(dirname(root), root, "Cannot find the repository root");
    root = dirname(root);
  }
  const store = join(root, ".cache/b/d/m/j");
  const source = readdirSync(store).sort().map(hash => join(store, hash, "node_modules/brepjs-opencascade/src"))
    .find(path => existsSync(join(path, "brepjs_single.js")) && existsSync(join(path, "brepjs_single.wasm")));
  assert.ok(source, "The repository's brepjs-opencascade cache is missing");
  const { default: init } = await import(pathToFileURL(join(source, "brepjs_single.js")).href);
  return init({ print: () => undefined, wasmBinary: readFileSync(join(source, "brepjs_single.wasm")) });
}

function stepPayload(oc, operand) {
  const scale = values => values.map(value => value * 1000);
  const point = new oc.gp_Pnt_3(...scale(operand.min));
  const box = new oc.BRepPrimAPI_MakeBox_3(point, ...scale(operand.size));
  const writer = new oc.STEPControl_Writer_1();
  const progress = new oc.Message_ProgressRange_1();
  const done = oc.IFSelect_ReturnStatus.IFSelect_RetDone;
  const path = "/" + operand.name;
  assert.equal(writer.Transfer_1(box.Shape(), oc.STEPControl_StepModelType.STEPControl_ManifoldSolidBrep, true, progress), done);
  assert.equal(writer.Write(path), done);
  const original = oc.FS.readFile(path, { encoding: "utf8" });
  oc.FS.unlink(path);
  const solidLabel = /MANIFOLD_SOLID_BREP\('',/gu;
  const productLabel = /PRODUCT\('[^']*',\s*'[^']*',\s*'',/gu;
  const fileLabel = /FILE_NAME\('[^']*','[^']*'/gu;
  for (const marker of [solidLabel, productLabel, fileLabel]) assert.equal([...original.matchAll(marker)].length, 1, String(marker));
  assert.match(original, /SI_UNIT\(\.MILLI\.,\.METRE\.\)/u);
  const text = original.replace(solidLabel, "MANIFOLD_SOLID_BREP('" + operand.label + "',")
    .replace(productLabel, "PRODUCT('" + operand.label + "','" + operand.label + "','',")
    .replace(fileLabel, "FILE_NAME('" + operand.name + "','2026-01-01T00:00:00'");
  return { name: operand.name, mimeType: "application/step", buffer: Buffer.from(text, "utf8") };
}

export async function booleanUnionStepPayloads() {
  const oc = await openCascade();
  return booleanUnionFixture.operands.map(operand => stepPayload(oc, operand));
}

function measure(oc, shape) {
  const box = new oc.Bnd_Box();
  oc.BRepBndLib.AddOptimal(shape, box, false, false);
  const xyz = point => [point.X(), point.Y(), point.Z()].map(value => value / 1000);
  const volume = new oc.GProp_GProps_1(), area = new oc.GProp_GProps_1();
  oc.BRepGProp.VolumeProperties_1(shape, volume, 1e-9, false);
  oc.BRepGProp.SurfaceProperties_2(shape, area, 1e-9, false);
  return { bounds: { min: xyz(box.CornerMin()), max: xyz(box.CornerMax()) }, volume: volume.Mass() / 1e9, surfaceArea: area.Mass() / 1e6 };
}

function shapes(oc, shape, kind) {
  const { TopAbs_SHAPE } = oc.TopAbs_ShapeEnum;
  const explorer = new oc.TopExp_Explorer_2(shape, oc.TopAbs_ShapeEnum[kind], TopAbs_SHAPE);
  const found = [];
  for (; explorer.More(); explorer.Next()) found.push(explorer.Current());
  return found;
}

function readStep(oc, payload) {
  const path = "/" + payload.name;
  oc.FS.writeFile(path, payload.buffer);
  const reader = new oc.STEPControl_Reader_1();
  assert.equal(reader.ReadFile_1(path), oc.IFSelect_ReturnStatus.IFSelect_RetDone);
  assert.equal(reader.NbRootsForTransfer(), 1);
  assert.equal(reader.TransferRoot(1, new oc.Message_ProgressRange_1()), true);
  oc.FS.unlink(path);
  return reader.OneShape();
}

export async function verifyBooleanUnionFixture() {
  const oc = await openCascade();
  const { operands, union } = booleanUnionFixture;
  const payloads = operands.map(operand => stepPayload(oc, operand));
  for (const [index, operand] of operands.entries()) {
    assert.deepEqual(stepPayload(oc, operand).buffer, payloads[index].buffer, "STEP bytes must be repeatable");
  }
  const imported = payloads.map(payload => readStep(oc, payload));
  const equalNear = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-8, `${actual} ≠ ${expected}`);
  const checkBounds = (actual, expected) => {
    for (const extent of ["min", "max"]) actual[extent].forEach((value, i) => equalNear(value, expected[extent][i]));
  };
  imported.forEach((shape, index) => {
    const { min, size } = operands[index];
    const actual = measure(oc, shape);
    assert.equal(shapes(oc, shape, "TopAbs_SOLID").length, 1);
    checkBounds(actual.bounds, { min, max: min.map((v, i) => v + size[i]) });
    equalNear(actual.volume, size.reduce((acc, dimension) => acc * dimension, 1));
  });
  const result = new oc.BRepAlgoAPI_Fuse_3(...imported, new oc.Message_ProgressRange_1()).Shape();
  const actual = measure(oc, result);
  checkBounds(actual.bounds, union.bounds);
  equalNear(actual.volume, union.volume);
  equalNear(actual.surfaceArea, union.surfaceArea);
  assert.equal(shapes(oc, result, "TopAbs_SOLID").length, union.solids);
  const actualEdges = new Set(shapes(oc, result, "TopAbs_EDGE").map(edge => {
    const curve = new oc.BRepAdaptor_Curve_2(oc.TopoDS_Cast.Edge(edge));
    const endpoints = [curve.FirstParameter(), curve.LastParameter()].map(parameter => {
      const point = curve.Value(parameter);
      return [point.X(), point.Y(), point.Z()].map(value => {
        const metres = value / 1000, rounded = Math.round(metres);
        equalNear(metres, rounded);
        return rounded;
      }).join(",");
    });
    return endpoints.sort().join("|");
  }));
  for (const edge of union.seam) {
    assert.ok(actualEdges.has(edge.map(point => point.join(",")).sort().join("|")), `OCCT fused topology is missing seam edge ${JSON.stringify(edge)}`);
  }
  return { bounds: actual.bounds, volume: actual.volume, surfaceArea: actual.surfaceArea, uniqueEdges: actualEdges.size, seamEdges: union.concaveSeam.edgeCount };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  console.log(JSON.stringify(await verifyBooleanUnionFixture()));
}
