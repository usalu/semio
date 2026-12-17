import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { modify, applyEdits } from "jsonc-parser";
import protobufjs from "protobufjs";
import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";

const schema = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const apply = process.argv[2] === "--apply";
assert(process.argv.length === 2 || (apply && process.argv.length === 3));
const fixture = JSON.parse(await readFile(new URL("./routed-pass-fixture.json", import.meta.url), "utf8"));
const measure = { measure: "routedPass", diameter: fixture.diameter, depth: fixture.depth, path: fixture.path, pose: fixture.pose };
const recipe = { recipe: "routedPass", diameter: "endmillDiameter", depth: "pocketDepth" };
const label = { en: "Routed pass", de: "Fräsbahn" };

function replace(source, before, after) {
  if (source.includes(after)) return source;
  assert.equal(source.split(before).length, 2, `missing or ambiguous schema anchor ${before}`);
  return source.replace(before, after);
}

function addVariant(source, path, kind) {
  const parsed = JSON.parse(source);
  const variants = path.reduce((value, key) => value[key], parsed);
  const existing = variants.find((variant) => variant.properties[kind].const === "routedPass");
  if (existing) return source;
  const template = variants.find((variant) => variant.properties[kind].const === (kind === "measure" ? "wetCure" : "pocketCut"));
  const field = (constraint, en, de, role) => {
    if (!template["x-semio-ui"]) return constraint;
    return { ...constraint, "x-semio-ui": { role, label: { en, de } } };
  };
  const tag = field({ const: "routedPass" }, label.en, label.de, "discriminator");
  if (tag["x-semio-ui"]) tag["x-semio-ui"].widget = "hidden";
  const positive = { type: "number", exclusiveMinimum: 0 };
  const pair = { type: "array", minItems: 2, maxItems: 2, items: { type: "number" } };
  const properties = kind === "measure" ? {
    measure: tag,
    diameter: field(positive, "Cutter diameter", "Fräserdurchmesser", "value"),
    depth: field(positive, "Cut depth", "Frästiefe", "value"),
    path: field({ type: "array", minItems: 2, maxItems: 2, uniqueItems: true, items: pair }, "Cut endpoints", "Endpunkte", "value"),
    pose: template.properties.pose,
  } : {
    recipe: tag,
    diameter: field({ type: "string", minLength: 1 }, "Cutter diameter parameter", "Parameter für Fräserdurchmesser", "value"),
    depth: field({ type: "string", minLength: 1 }, "Cut depth parameter", "Parameter für Frästiefe", "value"),
  };
  const variant = { type: "object", additionalProperties: false, required: Object.keys(properties), properties };
  if (template["x-semio-ui"]) variant["x-semio-ui"] = { label };
  return applyEdits(source, modify(source, [...path, -1], variant, { isArrayInsertion: true, formattingOptions: { tabSize: 2, insertSpaces: true } }));
}

const jsonProjections = [
  ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]], ["measure", "recipe"]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]], ["measure"]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]], ["measure"]],
  ...["🏭create-machine", "🔁replace-machine"].map((kind) => [
    `🧬️mutations/${kind}/🧬️schema/🔣️.json`,
    [["properties", ...(kind === "🏭create-machine" ? ["machine", "properties", "capabilities"] : ["newCapabilities"]), "items", "properties", "recipe", "oneOf"]],
    ["recipe"],
  ]),
];

function graphql(source) {
  if (source.includes("type Process3dMeasureRoutedPass {")) return source;
  source = replace(source, " | Process3dMeasureRecipeWetCure\n", " | Process3dMeasureRecipeWetCure | Process3dMeasureRecipeRoutedPass\n");
  source = replace(source,
    "type Process3dMeasureRecipeWetCure { recipe: String! duration: String! width: String! depth: String! }",
    "type Process3dMeasureRecipeWetCure { recipe: String! duration: String! width: String! depth: String! }\ntype Process3dMeasureRecipeRoutedPass { recipe: String! diameter: String! depth: String! }");
  source = replace(source, " | Process3dMeasureWetCure\n", " | Process3dMeasureWetCure | Process3dMeasureRoutedPass\n");
  return replace(source,
    "type Process3dMeasureWetCure { measure: String! durationSeconds: Binary64Word! blanketWidth: Binary64Word! blanketDepth: Binary64Word! pose: Process3dPose! }",
    "type Process3dMeasureWetCure { measure: String! durationSeconds: Binary64Word! blanketWidth: Binary64Word! blanketDepth: Binary64Word! pose: Process3dPose! }\ntype Process3dRoutePoint { x: Binary64Word! y: Binary64Word! }\ntype Process3dMeasureRoutedPass { measure: String! diameter: Binary64Word! depth: Binary64Word! path: [Process3dRoutePoint!]! pose: Process3dPose! }");
}

function protobuf(source) {
  if (source.includes("message Process3dMeasureRoutedPass {")) return source;
  source = replace(source, "    Process3dMeasureRecipeWetCure wet_cure = 10;", "    Process3dMeasureRecipeWetCure wet_cure = 10;\n    Process3dMeasureRecipeRoutedPass routed_pass = 11;");
  source = replace(source,
    "message Process3dMeasureRecipeWetCure { string duration = 1; string width = 2; string depth = 3; }",
    "message Process3dMeasureRecipeWetCure { string duration = 1; string width = 2; string depth = 3; }\nmessage Process3dMeasureRecipeRoutedPass { string diameter = 1; string depth = 2; }");
  source = replace(source, "    Process3dMeasureWetCure wet_cure = 4;", "    Process3dMeasureWetCure wet_cure = 4;\n    Process3dMeasureRoutedPass routed_pass = 5;");
  return replace(source,
    "message Process3dMeasureWetCure { double duration_seconds = 1; double blanket_width = 2; double blanket_depth = 3; Process3dPose pose = 4; }",
    "message Process3dMeasureWetCure { double duration_seconds = 1; double blanket_width = 2; double blanket_depth = 3; Process3dPose pose = 4; }\nmessage Process3dRoutePoint { double x = 1; double y = 2; }\nmessage Process3dMeasureRoutedPass { double diameter = 1; double depth = 2; repeated Process3dRoutePoint path = 3; Process3dPose pose = 4; }");
}

function typescript(source) {
  if (source.includes("function parseRoutedPass(")) return source;
  source = replace(source, "{type Binary64,parseBinary64}", "{type Binary64,parseBinary64,binary64Value}");
  source = replace(source, '|{recipe:"wetCure";duration:string;width:string;depth:string};', '|{recipe:"wetCure";duration:string;width:string;depth:string}|{recipe:"routedPass";diameter:string;depth:string};');
  source = replace(source, '|{measure:"wetCure";durationSeconds:Binary64;blanketWidth:Binary64;blanketDepth:Binary64;pose:Process3dPose};',
    '|{measure:"wetCure";durationSeconds:Binary64;blanketWidth:Binary64;blanketDepth:Binary64;pose:Process3dPose}|{measure:"routedPass";diameter:Binary64;depth:Binary64;path:Process3dRoutePath;pose:Process3dPose};\nexport type Process3dRoutePath=[[Binary64,Binary64],[Binary64,Binary64]];');
  source = replace(source, 'default:throw Error("Process3d unknown recipe")', 'case"routedPass":return{recipe:"routedPass",diameter:processText(r.diameter),depth:processText(r.depth)};default:throw Error("Process3d unknown recipe")');
  const parseRoute = `function routePoint(v:unknown):[Binary64,Binary64]{
  const point=processArray(v);
  if(point.length!==2)throw Error("Process3d route point requires two coordinates");
  const pair:[Binary64,Binary64]=[parseBinary64(point[0]),parseBinary64(point[1])];
  if(!pair.every(word=>Number.isFinite(binary64Value(word))))throw Error("Process3d route point requires finite coordinates");
  return pair;
}
function parseRoutedPass(r:Record<string,unknown>,pose:Process3dPose):Process3dMeasure{
  const points=processArray(r.path);
  if(points.length!==2)throw Error("Process3d route requires two endpoints");
  const path:Process3dRoutePath=[routePoint(points[0]),routePoint(points[1])];
  const [start,end]=path.map(point=>point.map(binary64Value));
  const length=Math.hypot(end[0]!-start[0]!,end[1]!-start[1]!);
  const diameter=parseBinary64(r.diameter),depth=parseBinary64(r.depth);
  if(![diameter,depth].every(word=>{const value=binary64Value(word);return Number.isFinite(value)&&value>0;}) ||
      !Number.isFinite(length)||length<=0||binary64Value(pose.angle)!==0 ||
      ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Process3d invalid routed pass");
  return{measure:"routedPass",diameter,depth,path,pose};
}
`;
  source = replace(source, "export function parseProcess3dMeasure(v:unknown):Process3dMeasure", parseRoute + "export function parseProcess3dMeasure(v:unknown):Process3dMeasure");
  return replace(source, 'default:throw Error("Process3d unknown measure")', 'case"routedPass":return parseRoutedPass(r,pose);default:throw Error("Process3d unknown measure")');
}

const leaves = [
  ["🔗️.graphql", graphql], ["📸️snapshot/🔗️.graphql", graphql],
  ["🛰️.proto", protobuf], ["📸️snapshot/🛰️.proto", protobuf],
  ["📸️snapshot/🟦️.ts", typescript],
  ...jsonProjections.map(([name, paths, kinds]) => [name, (source) => paths.reduce((text, path, index) => addVariant(text, path, kinds[index]), source)]),
];
const edits = await Promise.all(leaves.map(async ([name, transform]) => {
  const path = join(schema, name);
  const before = await readFile(path, "utf8");
  return { path, before, after: transform(before) };
}));
const invalidPaths = [[], [[0, 0]], [[0, 0], [0, 0]], [[0, 0], [1]], [[0, 0], [0, 1], [1, 1]]];
for (const [index, [, paths, kinds]] of jsonProjections.entries()) {
  const parsed = JSON.parse(edits[index + 5].after);
  for (const [at, path] of paths.entries()) {
    const kind = kinds[at], schema = path.reduce((value, key) => value[key], parsed);
    const check = new Ajv({ strict: false }).compile({ oneOf: schema, $defs: parsed.$defs });
    const candidate = kind === "measure" ? measure : recipe;
    assert.equal(check(candidate), true, JSON.stringify(check.errors));
    if (kind === "measure") {
      for (const path of invalidPaths) assert.equal(check({ ...measure, path }), false);
      assert.equal(check({ ...measure, depth: 0 }), false);
    }
  }
}
for (const { after } of edits.slice(0, 2)) {
  const definitions = parseGraphQL(after).definitions;
  for (const name of ["Process3dMeasure", "Process3dMeasureRecipe"]) {
    const routed = `${name}RoutedPass`;
    assert.equal(definitions.filter((def) => def.name?.value === routed).length, 1);
    assert.equal(definitions.find((def) => def.name?.value === name)?.types?.filter((type) => type.name.value === routed).length, 1);
  }
}
for (const { after } of edits.slice(2, 4)) {
  const parsed = protobufjs.parse(after);
  const type = parsed.root.lookupType(`${parsed.package}.Process3dMeasure`);
  assert.equal(type.fields.routedPass.id, 5);
  assert.equal(parsed.root.lookupType(`${parsed.package}.Process3dMeasureRecipe`).fields.routedPass.id, 11);
  const { measure: _, path, ...fields } = measure;
  const routedPass = { ...fields, path: path.map(([x, y]) => ({ x, y })) };
  const decoded = type.toObject(type.decode(type.encode(type.fromObject({ routedPass })).finish()), { defaults: true });
  assert.deepEqual(decoded.routedPass, routedPass);
}
const scalarModule = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(edits[4].after.replaceAll("@semio-tech/framework/value/ieee754", scalarModule));
const types = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
const wire = { ...measure, diameter: binary64(measure.diameter), depth: binary64(measure.depth),
  path: measure.path.map(point=>point.map(binary64)),
  pose: { position: measure.pose.position.map(binary64), axis: measure.pose.axis.map(binary64), angle: binary64(measure.pose.angle) } };
assert.deepEqual(types.parseProcess3dMeasureRecipe(recipe), recipe);
assert.deepEqual(types.parseProcess3dMeasure(wire).path.map(point=>point.map(binary64Value)), measure.path);
for(const path of invalidPaths)assert.throws(()=>types.parseProcess3dMeasure({...wire,path:path.map(point=>point.map(binary64))}));
assert.throws(()=>types.parseProcess3dMeasure({...wire,pose:{...wire.pose,angle:binary64(0.1)}}));
if (apply) {
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before);
    await writeFile(path, after);
  }
}
console.log(`${edits.every(({before, after}) => before === after) ? "Verified live" : apply ? "Updated" : "Verified prospective"} routed-pass JSON, GraphQL, protobuf and TypeScript schemas`);
