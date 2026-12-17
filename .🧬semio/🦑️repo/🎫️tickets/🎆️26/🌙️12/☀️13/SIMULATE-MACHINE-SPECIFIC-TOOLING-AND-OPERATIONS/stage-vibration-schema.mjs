import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/concrete-vibration.json", "utf8"));
const apply = Bun.argv.includes("--apply");
const tag = "vibrateConcrete";
const fields = ["needleRadius", "needleLength", "immersionDepth", "actionRadius", "durationSeconds"];
const bindings = ["needleRadius", "needleLength", "immersionDepth", "actionRadius", "duration"];
const recipe = { recipe: tag, ...Object.fromEntries(bindings.map(key => [key, key === "duration" ? "vibrationTime" : key])) };
const measure = { measure: tag, ...fixture.operation };
const edits = [];
const formattingOptions = { insertSpaces: true, tabSize: 2 };

function replace(source, anchor, updated) {
  assert.equal(source.split(anchor).length, 2, `missing or ambiguous anchor ${anchor}`);
  return source.replace(anchor, updated);
}

function insertVariant(source, path, kind) {
  const at = path.reduce((value, key) => value[key], JSON.parse(source));
  if (at.some(row => row.properties[kind]?.const === tag)) return source;
  const template = at.find(row => row.properties[kind]?.const === "wetCure");
  assert(template);
  const properties = {
    [kind]: { const: tag },
    ...Object.fromEntries((kind === "measure" ? fields : bindings).map(key => [key, kind === "measure"
      ? { type: "number", exclusiveMinimum: 0 }
      : { type: "string", minLength: 1 }])),
    ...(kind === "measure" ? { pose: template.properties.pose } : {}),
  };
  const edit = modify(source, [...path, -1], { type: "object", properties, additionalProperties: false, required: Object.keys(properties) },
    { isArrayInsertion: true, formattingOptions });
  return applyEdits(source, edit);
}

for (const [file, kinds] of [
  ["🔣️.json", [
    ["measure", ["$defs", "Process3dMeasure", "oneOf"]],
    ["recipe", ["$defs", "Process3dMeasureRecipe", "oneOf"]],
  ]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["measure", ["properties", "step", "properties", "measure", "oneOf"]]]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["measure", ["properties", "newMeasure", "oneOf"]]]],
  ["🧬️mutations/🏭create-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "machine", "properties", "capabilities", "items", "properties", "recipe", "oneOf"]]]],
  ["🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "newCapabilities", "items", "properties", "recipe", "oneOf"]]]],
]) {
  const path = root + file;
  const before = await readFile(path, "utf8");
  let after = kinds.reduce((value, [kind, at]) => insertVariant(value, at, kind), before);
  if (file === "🔣️.json" && !after.includes('"freshConcrete"')) {
    after = applyEdits(after, modify(after, ["$defs", "Process3dStock", "properties", "material", "enum", -1], "freshConcrete",
      { isArrayInsertion: true, formattingOptions }));
  }
  const json = JSON.parse(after);
  for (const [kind, at] of kinds) {
    const variants = at.reduce((value, key) => value[key], json);
    const accepts = new Ajv({ strict: false }).compile({ oneOf: variants, $defs: json.$defs });
    const candidate = kind === "measure" ? measure : recipe;
    assert(accepts(candidate), JSON.stringify(accepts.errors));
    if (kind === "measure") assert.equal(accepts({ ...candidate, immersionDepth: 0 }), false);
  }
  edits.push({ path, before, after });
}

const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
for (const parent of ["", "📸️snapshot/"]) {
  const graphPath = root + parent + "🔗️.graphql";
  const graph = await readFile(graphPath, "utf8");
  let graphAfter = graph;
  for (const [name, properties, member] of [["Process3dMeasureRecipe", bindings, "recipe"], ["Process3dMeasure", fields, "measure"]]) {
    const suffix = name + "VibrateConcrete";
    if (graphAfter.includes(`type ${suffix} {`)) continue;
    const union = graphAfter.split("\n").find(line => line.startsWith(`union ${name} = `));
    const definition = `type ${suffix} { ${member}: String! ${properties.map(key => `${key}: ${member === "measure" ? "Binary64Word" : "String"}!`).join(" ")}${member === "measure" ? " pose: Process3dPose!" : ""} }`;
    graphAfter = replace(graphAfter, union, `${union} | ${suffix}`);
    graphAfter += "\n" + definition + "\n";
  }
  if (!graphAfter.includes("FRESH_CONCRETE")) graphAfter = replace(graphAfter, "enum Process3dStockMaterial { CONCRETE }", "enum Process3dStockMaterial { CONCRETE FRESH_CONCRETE }");
  const document = parseGraphQL(graphAfter);
  assert.equal(document.definitions.filter(def => def.name?.value === "Process3dMeasureVibrateConcrete").length, 1);
  edits.push({ path: graphPath, before: graph, after: graphAfter });

  const protoPath = root + parent + "🛰️.proto";
  const proto = await readFile(protoPath, "utf8");
  let protoAfter = proto;
  for (const [name, properties, number] of [["Process3dMeasureRecipe", bindings, 14], ["Process3dMeasure", fields, 9]]) {
    const suffix = name + "VibrateConcrete";
    if (protoAfter.includes(`message ${suffix} {`)) continue;
    const anchor = protoAfter.split("\n").find(line => line.includes(`${name}ToolChange tool_change =`));
    assert(anchor);
    protoAfter = replace(protoAfter, anchor, `${anchor}\n    ${suffix} vibrate_concrete = ${number};`);
    const recipe = name === "Process3dMeasureRecipe";
    const members = properties.map((key, index) => `${recipe ? "string" : "double"} ${snake(key)} = ${index + 1};`);
    if (!recipe) members.push("Process3dPose pose = 6;");
    protoAfter += `\nmessage ${suffix} { ${members.join(" ")} }\n`;
  }
  if (!protoAfter.includes("PROCESS3D_STOCK_MATERIAL_FRESH_CONCRETE")) {
    const concrete = "  PROCESS3D_STOCK_MATERIAL_CONCRETE = 1;";
    protoAfter = replace(protoAfter, concrete, concrete + "\n  PROCESS3D_STOCK_MATERIAL_FRESH_CONCRETE = 2;");
  }
  const parsed = protobuf.parse(protoAfter);
  const type = parsed.root.lookupType(`${parsed.package}.Process3dMeasure`);
  const payload = { vibrateConcrete: fixture.operation };
  assert.equal(type.fields.vibrateConcrete.id, 9);
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push({ path: protoPath, before: proto, after: protoAfter });
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!tsAfter.includes('measure:"vibrateConcrete"')) {
  for (const [kind, type, properties] of [["recipe", "Process3dMeasureRecipe", bindings], ["measure", "Process3dMeasure", fields]]) {
    const anchor = tsAfter.split("\n").find(line => line.startsWith(`export type ${type}=`));
    assert(anchor?.endsWith(";"));
    const member = `{${kind}:"${tag}";${properties.map(key => `${key}:${kind === "recipe" ? "string" : "Binary64"}`).join(";")}${kind === "measure" ? ";pose:Process3dPose" : ""}}`;
    tsAfter = replace(tsAfter, anchor, anchor.slice(0, -1) + "|" + member + ";");
  }
  if (!tsAfter.includes('"freshConcrete"')) {
    tsAfter = replace(tsAfter, 'export type Process3dStockMaterial="concrete";', 'export type Process3dStockMaterial="concrete"|"freshConcrete";');
    tsAfter = replace(tsAfter, '["concrete"],"stock material"', '["concrete","freshConcrete"],"stock material"');
  }
  const recipeCase = `case"${tag}":return{recipe:"${tag}",${bindings.map(key => `${key}:processText(r.${key})`).join(",")}};`;
  const unknownRecipe = 'default:throw Error("Process3d unknown recipe")';
  tsAfter = replace(tsAfter, unknownRecipe, recipeCase + unknownRecipe);
  const parseMeasure = `case"${tag}":{const dimensions={${fields.map(key => `${key}:parseBinary64(r.${key})`).join(",")}};
    if(!Object.values(dimensions).every(word=>{const number=binary64Value(word);return Number.isFinite(number)&&number>0;})
      || binary64Value(dimensions.needleRadius)>binary64Value(dimensions.actionRadius)
      || binary64Value(dimensions.immersionDepth)>binary64Value(dimensions.needleLength)
      || binary64Value(pose.angle)!==0
      || ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Invalid concrete vibration");
    return{measure:"${tag}",...dimensions,pose};}`;
  const unknownMeasure = 'default:throw Error("Process3d unknown measure")';
  tsAfter = replace(tsAfter, unknownMeasure, parseMeasure + unknownMeasure);
}
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
const form = { measure: tag, ...Object.fromEntries(fields.map(key => [key, binary64(measure[key])])),
  pose: { angle: binary64(0), position: measure.pose.position.map(binary64), axis: measure.pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe), recipe);
assert.equal(binary64Value(projected.parseProcess3dMeasure(form).immersionDepth), measure.immersionDepth);
assert.throws(() => projected.parseProcess3dMeasure({ ...form, immersionDepth: binary64(3) }));
edits.push({ path: tsPath, before: ts, after: tsAfter });

if (apply) {
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} concrete vibration and fresh stock schemas in ${edits.length} projections`);
