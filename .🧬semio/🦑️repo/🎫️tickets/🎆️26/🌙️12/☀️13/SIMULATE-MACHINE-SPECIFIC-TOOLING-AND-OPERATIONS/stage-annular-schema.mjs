import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile(root + "💡️inferences/🧪️tests/🧫️cases/annular-drilling.json", "utf8"));
const tag = "annularDrill";
const recipeFields = ["diameter", "wallThickness", "strokeDepth"];
const measureFields = ["outerRadius", "wallThickness", "strokeDepth"];
const requiredMaterial = "mildSteel";
const recipe = { recipe: tag, ...Object.fromEntries(recipeFields.map(key => [key, key])), requiredMaterial };
const dimensions = Object.fromEntries(measureFields.map(key => [key, fixture.tool[key]]));
const pose = { position: fixture.tool.entry, axis: [0, 0, 1], angle: 0 };
const measure = { measure: tag, ...dimensions, requiredMaterial, pose };
const edits = [];
const replace = (text, old, updated) => {
  assert.equal(text.split(old).length, 2, old);
  return text.replace(old, updated);
};

for (const [file, kinds] of [
  ["🔣️.json", [["measure", ["$defs", "Process3dMeasure", "oneOf"]], ["recipe", ["$defs", "Process3dMeasureRecipe", "oneOf"]]]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["measure", ["properties", "step", "properties", "measure", "oneOf"]]]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["measure", ["properties", "newMeasure", "oneOf"]]]],
  ["🧬️mutations/🏭create-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "machine", "properties", "capabilities", "items", "properties", "recipe", "oneOf"]]]],
  ["🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "newCapabilities", "items", "properties", "recipe", "oneOf"]]]],
]) {
  const fullPath = root + file;
  const before = await readFile(fullPath, "utf8");
  let after = before;
  for (const [kind, at] of kinds) {
    const list = json => at.reduce((value, key) => value[key], json);
    const variants = list(JSON.parse(after));
    const old = variants.find(row => row.properties[kind]?.const === "bandSawCurve");
    assert(old);
    if (!variants.some(row => row.properties[kind]?.const === tag)) {
      const fields = kind === "recipe" ? recipeFields : measureFields;
      const properties = { [kind]: { const: tag },
        ...Object.fromEntries(fields.map(key => [key, kind === "recipe" ? { type: "string", minLength: 1 } : { type: "number", exclusiveMinimum: 0 }])),
        requiredMaterial: { enum: ["concrete", "mildSteel"] },
        ...(kind === "measure" ? { pose: old.properties.pose } : {}),
      };
      after = applyEdits(after, modify(after, [...at, -1], { type: "object", properties, additionalProperties: false,
        required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
    }
    const json = JSON.parse(after);
    const accepts = new Ajv({ strict: false }).compile({ oneOf: list(json), $defs: json.$defs });
    const sample = kind === "measure" ? measure : recipe;
    assert(accepts(sample), JSON.stringify(accepts.errors));
    assert(accepts({ ...sample, requiredMaterial: "concrete" }));
    assert(!accepts({ ...sample, requiredMaterial: "freshConcrete" }));
    if (kind === "measure") assert(!accepts({ ...sample, wallThickness: 0 }));
  }
  edits.push([fullPath, before, after]);
}

const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
for (const parent of ["", "📸️snapshot/"]) {
  const graphPath = root + parent + "🔗️.graphql";
  const protoPath = root + parent + "🛰️.proto";
  const graph = await readFile(graphPath, "utf8");
  const proto = await readFile(protoPath, "utf8");
  let graphAfter = graph;
  let protoAfter = proto;
  if (!graphAfter.includes("enum Process3dAnnularMaterial")) graphAfter += "\nenum Process3dAnnularMaterial { CONCRETE MILD_STEEL }\n";
  for (const [name, kind, ordinal, fields] of [
    ["Process3dMeasureRecipe", "recipe", 18, recipeFields],
    ["Process3dMeasure", "measure", 13, measureFields],
  ]) {
    const suffix = name + "AnnularDrill";
    if (!graphAfter.includes("type " + suffix + " {")) {
      const union = graphAfter.split("\n").find(line => line.startsWith("union " + name + " = "));
      const members = fields.map(key => key + ": " + (kind === "recipe" ? "String" : "Binary64Word") + "!").join(" ");
      graphAfter = replace(graphAfter, union, union + " | " + suffix);
      graphAfter += "\ntype " + suffix + " { " + kind + ": String! " + members + " requiredMaterial: Process3dAnnularMaterial!"
        + (kind === "measure" ? " pose: Process3dPose!" : "") + " }\n";
    }
    if (!protoAfter.includes("message " + suffix + " {")) {
      const anchor = protoAfter.split("\n").find(line => line.includes(name + "BandSawCurve band_saw_curve ="));
      const members = fields.map((key, index) => (kind === "recipe" ? "string " : "double ") + snake(key) + " = " + (index + 1) + ";");
      members.push("Process3dStockMaterial required_material = 4;");
      if (kind === "measure") members.push("Process3dPose pose = 5;");
      protoAfter = replace(protoAfter, anchor, anchor + "\n    " + suffix + " annular_drill = " + ordinal + ";");
      protoAfter += "\nmessage " + suffix + " { " + members.join(" ") + " }\n";
    }
  }
  assert.equal(parseGraphQL(graphAfter).definitions.filter(def => def.name?.value === "Process3dMeasureAnnularDrill").length, 1);
  const parsed = protobuf.parse(protoAfter);
  const measureType = parsed.root.lookupType(parsed.package + ".Process3dMeasure");
  const recipeType = parsed.root.lookupType(parsed.package + ".Process3dMeasureRecipe");
  assert.equal(measureType.fields.annularDrill.id, 13);
  assert.equal(recipeType.fields.annularDrill.id, 18);
  const payload = { annularDrill: { ...dimensions, requiredMaterial: 3, pose } };
  assert.deepEqual(measureType.toObject(measureType.decode(measureType.encode(measureType.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!tsAfter.includes('measure:"annularDrill"')) {
  const material = 'export type Process3dStockMaterial=';
  const narrow = 'export type Process3dAnnularMaterial="concrete"|"mildSteel";';
  tsAfter = replace(tsAfter, material, narrow + "\n" + material);
  for (const [kind, type, fields] of [["recipe", "Process3dMeasureRecipe", recipeFields], ["measure", "Process3dMeasure", measureFields]]) {
    const anchor = tsAfter.split("\n").find(line => line.startsWith("export type " + type + "="));
    assert(anchor?.endsWith(";"));
    const members = fields.map(key => key + ":" + (kind === "recipe" ? "string" : "Binary64")).join(";");
    tsAfter = replace(tsAfter, anchor, anchor.slice(0, -1) + '|{' + kind + ':"' + tag + '";' + members
      + ";requiredMaterial:Process3dAnnularMaterial" + (kind === "measure" ? ";pose:Process3dPose" : "") + "};");
  }
  const parseMaterial = 'oneOf<Process3dAnnularMaterial>(r.requiredMaterial,["concrete","mildSteel"],"annular drill material")';
  const unknownRecipe = 'default:throw Error("Process3d unknown recipe")';
  tsAfter = replace(tsAfter, unknownRecipe, 'case"annularDrill":return{recipe:"annularDrill",'
    + recipeFields.map(key => key + ":processText(r." + key + ")").join(",") + ",requiredMaterial:" + parseMaterial + "};" + unknownRecipe);
  const unknownMeasure = 'default:throw Error("Process3d unknown measure")';
  tsAfter = replace(tsAfter, unknownMeasure, 'case"annularDrill":return parseAnnularDrill(r,pose);' + unknownMeasure);
  const type = 'export function parseProcess3dMeasure(v:unknown):Process3dMeasure{';
  tsAfter = replace(tsAfter, type, `function parseAnnularDrill(r:Record<string,unknown>,pose:Process3dPose):Process3dMeasure{
  const dimensions={${measureFields.map(key => key + ":parseBinary64(r." + key + ")").join(",")}};
  const requiredMaterial=${parseMaterial};
  if(!Object.values(dimensions).every(word=>{const value=binary64Value(word);return Number.isFinite(value)&&value>0;})
    || binary64Value(dimensions.wallThickness)>=binary64Value(dimensions.outerRadius) || binary64Value(pose.angle)!==0
    || ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Invalid annular drill");
  return{measure:"annularDrill",...dimensions,requiredMaterial,pose};
}
` + type);
}
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const form = { measure: tag, ...Object.fromEntries(measureFields.map(key => [key, binary64(measure[key])])), requiredMaterial,
  pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe), recipe);
assert.deepEqual(projected.parseProcess3dMeasure(form), form);
assert.throws(() => projected.parseProcess3dMeasure({ ...form, wallThickness: form.outerRadius }));
assert.throws(() => projected.parseProcess3dMeasure({ ...form, requiredMaterial: "timber" }));
edits.push([tsPath, ts, tsAfter]);

const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [file, before] of edits) assert.equal(await readFile(file, "utf8"), before, file);
  for (const [file, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(file, "utf8"), before, file);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " annular drill schemas in " + edits.length + " projections");
