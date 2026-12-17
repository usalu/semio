import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile(root + "💡️inferences/🧪️tests/🧫️cases/blind-rivet.json", "utf8"));
const fields = ["shankRadius","bodyLength","minGrip","maxGrip","minRadialClearance","maxRadialClearance","headRadius","headHeight","upsetRadius","upsetHeight","noseRadius","noseLength","mandrelRadius"];
const values = Object.fromEntries(fields.map(key => [key, fixture.tool[key]]));
const pose = { position: fixture.pose, axis: [0, 0, 1], angle: 0 };
const measure = { measure: "blindRivet", lowerInput: fixture.lower.id, ...values, pose };
const recipe = { recipe: "blindRivet", ...Object.fromEntries(fields.map(key => [key, key])) };
const edits = [];
const replace = (text, old, updated) => {
  assert(old);
  assert.equal(text.split(old).length, 2, old);
  return text.replace(old, updated);
};

for (const [file, projections] of [
  ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]]],
]) {
  const name = root + file;
  const before = await readFile(name, "utf8");
  let after = before;
  for (const at of projections) {
    const isRecipe = at.includes("Process3dMeasureRecipe");
    const kind = isRecipe ? "recipe" : "measure";
    const list = json => at.reduce((value, key) => value[key], json);
    const variants = list(JSON.parse(after));
    if (!variants.some(row => row.properties[kind].const === "blindRivet")) {
      const positive = { type: "number", exclusiveMinimum: 0 };
      const properties = {
        [kind]: { const: "blindRivet" },
        ...(isRecipe ? {} : { lowerInput: { type: "string", minLength: 1 } }),
        ...Object.fromEntries(fields.map(key => [key, isRecipe ? { type: "string", minLength: 1 } : positive])),
        ...(isRecipe ? {} : { pose: variants.find(row => row.properties.measure.const === "placeMember").properties.pose }),
      };
      after = applyEdits(after, modify(after, [...at, -1], { type: "object", properties, additionalProperties: false,
        required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
    }
    const json = JSON.parse(after);
    const accepts = new Ajv({ strict: false }).compile({ oneOf: list(json), $defs: json.$defs });
    assert(accepts(isRecipe ? recipe : measure), JSON.stringify(accepts.errors));
    if (!isRecipe) {
      assert(!accepts({ ...measure, shankRadius: 0 }));
      assert(!accepts({ ...measure, lowerInput: "" }));
    }
  }
  edits.push([name, before, after]);
}

const snake = key => key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
for (const parent of ["", "📸️snapshot/"]) {
  const graphPath = root + parent + "🔗️.graphql";
  const protoPath = root + parent + "🛰️.proto";
  const graph = await readFile(graphPath, "utf8");
  const proto = await readFile(protoPath, "utf8");
  let graphAfter = graph;
  let protoAfter = proto;
  for (const [kind, tag, sample] of [["Measure", 17, measure], ["MeasureRecipe", 21, recipe]]) {
    const isRecipe = kind === "MeasureRecipe";
    const union = "Process3d" + kind;
    const name = union + "BlindRivet";
    const keys = [...(isRecipe ? [] : ["lowerInput"]), ...fields, ...(isRecipe ? [] : ["pose"])];
    if (!graphAfter.includes("type " + name + " {")) {
      const line = graphAfter.split("\n").find(line => line.startsWith("union " + union + " = "));
      graphAfter = replace(graphAfter, line, line + " | " + name);
      const f = keys.map(key => key + ": " + (key === "pose" ? "Process3dPose!" : isRecipe || key === "lowerInput" ? "String!" : "Binary64Word!"));
      graphAfter += "\ntype " + name + " { " + (isRecipe ? "recipe" : "measure") + ": String! " + f.join(" ") + " }\n";
    }
    if (!protoAfter.includes("message " + name + " {")) {
      const anchor = protoAfter.split("\n").find(line => line.includes(union + "SpotWeld spot_weld ="));
      protoAfter = replace(protoAfter, anchor, anchor + "\n    " + name + " blind_rivet = " + tag + ";");
      const f = keys.map((key, index) => (key === "pose" ? "Process3dPose" : isRecipe || key === "lowerInput" ? "string" : "double") + " " + snake(key) + " = " + (index + 1) + ";");
      protoAfter += "\nmessage " + name + " { " + f.join(" ") + " }\n";
    }
    assert(parseGraphQL(graphAfter).definitions.some(value => value.name?.value === name));
    const parsed = protobuf.parse(protoAfter);
    const type = parsed.root.lookupType(parsed.package + "." + union);
    assert.equal(type.fields.blindRivet.id, tag);
    const payload = { blindRivet: Object.fromEntries(keys.map(key => [key, sample[key]])) };
    assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  }
  edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
for (const [name, isRecipe] of [["Process3dMeasure", false], ["Process3dMeasureRecipe", true]]) {
  const kind = isRecipe ? "recipe" : "measure";
  const discriminant = kind + ':"blindRivet"';
  if (tsAfter.includes(discriminant)) continue;
  const union = tsAfter.split("\n").find(line => line.startsWith("export type " + name + "="));
  const declarations = fields.map(key => key + ":" + (isRecipe ? "string" : "Binary64")).join(";");
  const extra = isRecipe ? "" : ";lowerInput:string;pose:Process3dPose";
  tsAfter = replace(tsAfter, union, union.slice(0, -1) + "|{" + discriminant + ";" + declarations + extra + "};");
  if (isRecipe) {
    const anchor = 'default:throw Error("Process3d unknown recipe")';
    const args = fields.map(key => key + ":processText(r." + key + ")").join(",");
    tsAfter = replace(tsAfter, anchor, 'case"blindRivet":return{' + discriminant + "," + args + "};" + anchor);
  } else {
    const anchor = 'case"spotWeld":{';
    const args = fields.map(key => key + ":parseBinary64(r." + key + ")").join(",");
    tsAfter = replace(tsAfter, anchor, 'case"blindRivet":{\n' +
      '  const dimensions={' + args + '};\n' +
      '  const lowerInput=processText(r.lowerInput);\n' +
      '  if (!lowerInput || !Object.values(dimensions).map(binary64Value).every(v=>Number.isFinite(v)&&v>0) ||\n' +
      '    binary64Value(pose.angle)!==0 || ![...pose.position,...pose.axis].map(binary64Value).every(Number.isFinite)) {\n' +
      '    throw Error("Invalid blind rivet");\n  }\n' +
      '  return{measure:"blindRivet",lowerInput,...dimensions,pose};\n}' + anchor);
  }
}
edits.push([tsPath, ts, tsAfter]);
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const native = { ...measure, ...Object.fromEntries(fields.map(key => [key, binary64(values[key])])),
  pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasure(native), native);
assert.throws(() => projected.parseProcess3dMeasure({ ...native, shankRadius: binary64(0) }));
assert.throws(() => projected.parseProcess3dMeasure({ ...native, lowerInput: "" }));

const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " blind rivet schemas in " + edits.length + " projections");
