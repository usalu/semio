import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import { buildASTSchema, getNamedType, isObjectType, isUnionType, parse } from "graphql";
import { parse as parseProto, Root } from "protobufjs";

const artifacts = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts";
const standard = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const cases = [
  ["🖼️bitmap", "BitmapSnapshot", "BitmapMutation", "BitmapDiff", "BitmapSolver", "ChangeSolver"],
  ["🔲️grid2d", "Grid2dSnapshot", "Grid2dMutation", "Grid2dDiff", "WfcSolver2d", "ChangeSolver"],
  ["🧱️grid3d", "Grid3dSnapshot", "Grid3dMutation", "Grid3dDiff", "Grid3dSolver", "ChangeSolver"],
  ["◻️2d", "Wfc2dSnapshot", "Wfc2dMutation", "Wfc2dDiff", "Wfc2dSolver", "Wfc2dChangeSolver"],
  ["🧊️3d", "Wfc3dSnapshot", "Wfc3dMutation", "Wfc3dDiff", "Wfc3dSolver", "ChangeSolver"],
] as const;
const surfaces = ["📸️snapshot", "🧬️mutations", "🔺️diff"];
const componentSchema = readFileSync("🧰️framework/🔨️modules/🧬️schema/⚛️component/🦀️.rs", "utf8");
const preamble = componentSchema.split("pub const GRAPHQL_STATE_PREAMBLE: &str =")[1]
  .split('";')[0].split("\n").slice(1).map(line => line.replace(/(?:\\n)?\\$/, "")).join("\n");

for (const [artifact, snapshot, mutation, diff, solver, change] of cases) {
  const read = (surface: string, schema: string) => readFileSync(join(artifacts, artifact, standard, surface, schema), "utf8");
  const graph = buildASTSchema(parse([preamble, ...surfaces.map(surface => read(surface, "🔗️.graphql"))].join("\n")));
  for (const owner of [snapshot, diff]) {
    const type = graph.getType(owner);
    assert(isObjectType(type), owner);
    assert.equal(getNamedType(type.getFields().solver.type).name, solver);
  }
  const graphChange = graph.getType(change);
  const graphSolver = graph.getType(solver);
  assert(isObjectType(graphChange) && isObjectType(graphSolver));
  const graphChangeFields = graphChange.getFields();
  const nested = "solver" in graphChangeFields;
  if (nested) {
    assert.equal(getNamedType(graphChangeFields.solver.type).name, solver);
  } else {
    assert.deepEqual(Object.keys(graphChangeFields), Object.keys(graphSolver.getFields()));
    for (const [field, def] of Object.entries(graphSolver.getFields())) {
      assert.equal(String(graphChangeFields[field].type), String(def.type));
    }
  }
  const union = graph.getType(mutation);
  if (isUnionType(union)) {
    assert(union.getTypes().some(type => type.name === change), mutation);
  } else {
    assert(isObjectType(union), mutation);
    assert(Object.values(union.getFields()).some(field => getNamedType(field.type).name === change), mutation);
  }

  const root = new Root();
  const packages = surfaces.map(surface => parseProto(read(surface, "🛰️.proto")).package);
  const schemaRoot = resolve(artifacts, artifact, standard);
  root.resolvePath = (_, target) => isAbsolute(target) ? target : join(schemaRoot, target);
  root.loadSync(surfaces.slice(1).map(surface => resolve(schemaRoot, surface, "🛰️.proto"))).resolveAll();
  const typeNames = [snapshot, mutation, diff];
  const types = typeNames.map((name, index) => root.lookupType(`${packages[index]}.${name}`));
  const [snapshotProto, mutationProto, diffProto] = types;
  for (const type of [snapshotProto, diffProto]) {
    assert.equal(type.fields.solver.resolve().resolvedType?.name, solver);
  }
  const caseField = mutationProto.fields.changeSolver;
  const changeProto = root.lookupType(`${packages[1]}.${change}`);
  assert.equal(caseField.resolve().resolvedType, changeProto);
  if (nested) {
    assert.equal(changeProto.fields.solver.resolve().resolvedType?.name, solver);
  } else {
    assert.deepEqual(Object.keys(changeProto.fields), Object.keys(root.lookupType(`${packages[0]}.${solver}`).fields));
  }
  const feature = { changeSolver: nested ? { solver: { maxAttempts: 7 } } : { maxAttempts: 7 } };
  assert.equal(mutationProto.verify(feature), null);
  assert.deepEqual(mutationProto.toObject(mutationProto.decode(mutationProto.encode(feature).finish())), feature);
  if (artifact === "🔲️grid2d") {
    assert.equal(graph.getType("WfcTileSymmetry2d")?.name, "WfcTileSymmetry2d");
    const symmetryField = mutationProto.fields.changeTileSymmetry;
    assert.equal(symmetryField.resolve().resolvedType?.name, "ChangeTileSymmetry");
    const tilePatch = root.lookupType(`${packages[2]}.Grid2dTilePatch`);
    assert.equal(tilePatch.fields.symmetry.resolve().resolvedType?.name, "WfcTileSymmetry2d");
  }
  console.log(`${artifact} SDL and protobuf solver contract`);
}
