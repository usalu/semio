import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { parse as parseGraphQL } from "graphql";
import protobufjs from "protobufjs";
import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";

const schema = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const apply = process.argv[2] === "--apply";
assert(process.argv.length === 2 || (apply && process.argv.length === 3));

function replace(source, before, after) {
  if (source.includes(after)) return source;
  assert.equal(source.split(before).length, 2, `missing or ambiguous schema anchor ${before}`);
  return source.replace(before, after);
}

function graphql(source) {
  source = replace(source,
    " | Process3dMeasureRecipeSphereAttach\n",
    " | Process3dMeasureRecipeSphereAttach | Process3dMeasureRecipeWetCure\n");
  source = replace(source,
    "type Process3dMeasureRecipeSphereAttach { recipe: String! radius: String! }",
    "type Process3dMeasureRecipeSphereAttach { recipe: String! radius: String! }\ntype Process3dMeasureRecipeWetCure { recipe: String! duration: String! width: String! depth: String! }");
  source = replace(source,
    "type Process3dStock {\n  id: String!\n  label: String!",
    "enum Process3dStockMaterial { CONCRETE }\n\ntype Process3dStock {\n  id: String!\n  label: String!\n  material: Process3dStockMaterial");
  source = replace(source,
    "union Process3dMeasure = Process3dMeasureCut | Process3dMeasureDrill | Process3dMeasureAttach",
    "union Process3dMeasure = Process3dMeasureCut | Process3dMeasureDrill | Process3dMeasureAttach | Process3dMeasureWetCure");
  return replace(source,
    "type Process3dMeasureAttach { measure: String! component: Process3dWorkingSolid! pose: Process3dPose! }",
    "type Process3dMeasureAttach { measure: String! component: Process3dWorkingSolid! pose: Process3dPose! }\ntype Process3dMeasureWetCure { measure: String! durationSeconds: Binary64Word! blanketWidth: Binary64Word! blanketDepth: Binary64Word! pose: Process3dPose! }");
}

function protobuf(source) {
  source = replace(source,
    "    Process3dMeasureRecipeSphereAttach sphere_attach = 9;",
    "    Process3dMeasureRecipeSphereAttach sphere_attach = 9;\n    Process3dMeasureRecipeWetCure wet_cure = 10;");
  source = replace(source,
    "message Process3dMeasureRecipeSphereAttach { string radius = 1; }",
    "message Process3dMeasureRecipeSphereAttach { string radius = 1; }\nmessage Process3dMeasureRecipeWetCure { string duration = 1; string width = 2; string depth = 3; }");
  source = replace(source,
    "message Process3dStock {\n  string id = 1;\n  string label = 2;\n  Process3dWorkingSolid solid = 3;\n  Process3dPose pose = 4;",
    "enum Process3dStockMaterial {\n  PROCESS3D_STOCK_MATERIAL_UNSPECIFIED = 0;\n  PROCESS3D_STOCK_MATERIAL_CONCRETE = 1;\n}\n\nmessage Process3dStock {\n  string id = 1;\n  string label = 2;\n  Process3dWorkingSolid solid = 3;\n  Process3dPose pose = 4;\n  optional Process3dStockMaterial material = 5;");
  source = replace(source,
    "    Process3dMeasureAttach attach = 3;",
    "    Process3dMeasureAttach attach = 3;\n    Process3dMeasureWetCure wet_cure = 4;");
  return replace(source,
    "message Process3dMeasureAttach { Process3dWorkingSolid component = 1; Process3dPose pose = 2; }",
    "message Process3dMeasureAttach { Process3dWorkingSolid component = 1; Process3dPose pose = 2; }\nmessage Process3dMeasureWetCure { double duration_seconds = 1; double blanket_width = 2; double blanket_depth = 3; Process3dPose pose = 4; }");
}

function typescript(source) {
  source = replace(source,
    '|{recipe:"sphereAttach";radius:string};',
    '|{recipe:"sphereAttach";radius:string}|{recipe:"wetCure";duration:string;width:string;depth:string};');
  source = replace(source,
    "export interface Process3dStock{id:string;label:string;solid:Process3dWorkingSolid;pose:Process3dPose}",
    'export type Process3dStockMaterial="concrete";\nexport interface Process3dStock{id:string;label:string;solid:Process3dWorkingSolid;pose:Process3dPose;material?:Process3dStockMaterial}');
  source = replace(source,
    '|{measure:"attach";component:Process3dWorkingSolid;pose:Process3dPose};',
    '|{measure:"attach";component:Process3dWorkingSolid;pose:Process3dPose}|{measure:"wetCure";durationSeconds:Binary64;blanketWidth:Binary64;blanketDepth:Binary64;pose:Process3dPose};');
  source = replace(source,
    'case"sphereAttach":return{recipe:"sphereAttach",radius:processText(r.radius)};default:throw Error("Process3d unknown recipe")',
    'case"sphereAttach":return{recipe:"sphereAttach",radius:processText(r.radius)};case"wetCure":return{recipe:"wetCure",duration:processText(r.duration),width:processText(r.width),depth:processText(r.depth)};default:throw Error("Process3d unknown recipe")');
  source = replace(source,
    "label:processText(r.label),solid:parseProcess3dWorkingSolid(r.solid),pose:parseProcess3dPose(r.pose)",
    'label:processText(r.label),solid:parseProcess3dWorkingSolid(r.solid),pose:parseProcess3dPose(r.pose),...(r.material===undefined?{}:{material:oneOf<Process3dStockMaterial>(r.material,["concrete"],"stock material")})');
  return replace(source,
    'case"attach":return{measure:"attach",component:parseProcess3dWorkingSolid(r.component),pose};default:throw Error("Process3d unknown measure")',
    'case"attach":return{measure:"attach",component:parseProcess3dWorkingSolid(r.component),pose};case"wetCure":return{measure:"wetCure",durationSeconds:parseBinary64(r.durationSeconds),blanketWidth:parseBinary64(r.blanketWidth),blanketDepth:parseBinary64(r.blanketDepth),pose};default:throw Error("Process3d unknown measure")');
}

const projections = [
  ["🔗️.graphql", graphql],
  ["📸️snapshot/🔗️.graphql", graphql],
  ["🛰️.proto", protobuf],
  ["📸️snapshot/🛰️.proto", protobuf],
  ["📸️snapshot/🟦️.ts", typescript],
];
const edits = await Promise.all(projections.map(async ([name, transform]) => {
  const path = join(schema, name);
  const before = await readFile(path, "utf8");
  return { path, before, after: transform(before) };
}));
const graphqlContract = /^(?:union|enum|type) Process3d(?:Measure|Stock).*$/gm;
const protobufContract = /^(?:message Process3dMeasure|message Process3dStock|enum Process3dStock|.*\bwet_cure =|.*\bmaterial =).*$/gm;
assert.deepEqual(edits[0].after.match(graphqlContract), edits[1].after.match(graphqlContract), "GraphQL curing definitions disagree");
assert.deepEqual(edits[2].after.match(protobufContract), edits[3].after.match(protobufContract), "protobuf curing definitions disagree");
const fixture = JSON.parse(await readFile(new URL("./wet-cure-language-fixture.json", import.meta.url), "utf8"));
for (const { after } of edits.slice(0, 2)) {
  const definitions = parseGraphQL(after).definitions;
  for (const [union, member] of [["Process3dMeasure", "Process3dMeasureWetCure"], ["Process3dMeasureRecipe", "Process3dMeasureRecipeWetCure"]]) {
    assert(definitions.find((definition) => definition.name?.value === union)?.types?.some((type) => type.name.value === member));
  }
  assert(definitions.find((definition) => definition.name?.value === "Process3dStock")?.fields.some((field) => field.name.value === "material"));
}
for (const { after } of edits.slice(2, 4)) {
  const parsed = protobufjs.parse(after);
  const measure = parsed.root.lookupType(`${parsed.package}.Process3dMeasure`);
  const stock = parsed.root.lookupType(`${parsed.package}.Process3dStock`);
  const recipe = parsed.root.lookupType(`${parsed.package}.Process3dMeasureRecipe`);
  const { measure: _, ...fields } = fixture.measure;
  const { recipe: _recipe, ...recipeFields } = fixture.recipe;
  const normalize = (type, input, field) => type.toObject(type.decode(type.encode(type.fromObject(input)).finish()), { defaults: true, enums: String })[field];
  assert.deepEqual(normalize(measure, { wetCure: fields }, "wetCure"), fields);
  assert.deepEqual(normalize(recipe, { wetCure: recipeFields }, "wetCure"), recipeFields);
  assert.equal(normalize(stock, { material: "PROCESS3D_STOCK_MATERIAL_CONCRETE" }, "material"), "PROCESS3D_STOCK_MATERIAL_CONCRETE");
}
const scalarModule = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(edits[4].after.replaceAll("@semio-tech/framework/value/ieee754", scalarModule));
const types = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
const { pose, durationSeconds, blanketWidth, blanketDepth } = fixture.measure;
const wirePose = { position: pose.position.map(binary64), axis: pose.axis.map(binary64), angle: binary64(pose.angle) };
const wireMeasure = { ...fixture.measure, durationSeconds: binary64(durationSeconds), blanketWidth: binary64(blanketWidth), blanketDepth: binary64(blanketDepth), pose: wirePose };
const stock = { id: "concrete", label: "Concrete", solid: { kind: "box", width: binary64(1), depth: binary64(1), height: binary64(1) }, pose: wirePose };
assert.deepEqual(types.parseProcess3dMeasureRecipe(fixture.recipe), fixture.recipe);
const measured = types.parseProcess3dMeasure(wireMeasure);
assert.deepEqual([measured.durationSeconds, measured.blanketWidth, measured.blanketDepth].map(binary64Value), [durationSeconds, blanketWidth, blanketDepth]);
assert.equal(types.parseProcess3dStock({ ...stock, material: fixture.material }).material, fixture.material);
assert.throws(() => types.parseProcess3dStock({ ...stock, material: "unknown" }));
assert.throws(() => types.parseProcess3dMeasure({ ...wireMeasure, durationSeconds: undefined }));
if (apply) {
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before);
  for (const { path, before, after } of edits) {
    if (before !== after) {
      assert.equal(await readFile(path, "utf8"), before);
      await writeFile(path, after);
    }
  }
}
console.log(`${apply ? "Updated" : "Verified prospective"} GraphQL, protobuf and TypeScript wet-cure schema leaves`);
