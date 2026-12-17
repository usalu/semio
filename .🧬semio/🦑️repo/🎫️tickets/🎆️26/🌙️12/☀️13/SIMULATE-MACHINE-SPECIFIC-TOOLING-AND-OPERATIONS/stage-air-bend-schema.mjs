import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/press-brake.json", "utf8"));
const apply = Bun.argv.includes("--apply");
const tag = "airBend";
const fields = ["dieOpening", "bendLength", "maxStroke", "bendRadius", "bendAngle", "maxThickness", "tableLength"];
const recipe = { recipe: tag, ...Object.fromEntries(fields.map(key => [key, key])) };
const { dieOpening, span: bendLength, maxStroke, insideRadius: bendRadius, angle: bendAngle, ratedThickness: maxThickness, tableLength, pose } = fixture.tool;
const physical = { dieOpening, bendLength, maxStroke, bendRadius, bendAngle, maxThickness, tableLength, pose };
const measure = { measure: tag, ...physical };
const edits = [];
const formattingOptions = { insertSpaces: true, tabSize: 2 };

function replace(source, anchor, updated) {
  assert.equal(source.split(anchor).length, 2, `missing or ambiguous source ${anchor}`);
  return source.replace(anchor, updated);
}

for (const [file, kinds] of [
  ["🔣️.json", [["measure", ["$defs", "Process3dMeasure", "oneOf"]], ["recipe", ["$defs", "Process3dMeasureRecipe", "oneOf"]]]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["measure", ["properties", "step", "properties", "measure", "oneOf"]]]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["measure", ["properties", "newMeasure", "oneOf"]]]],
  ["🧬️mutations/🏭create-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "machine", "properties", "capabilities", "items", "properties", "recipe", "oneOf"]]]],
  ["🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json", [["recipe", ["properties", "newCapabilities", "items", "properties", "recipe", "oneOf"]]]],
]) {
  const path = root + file;
  const before = await readFile(path, "utf8");
  let after = before;
  for (const [kind, at] of kinds) {
    let json = JSON.parse(after);
    let variants = at.reduce((value, key) => value[key], json);
    const reference = variants.find(row => row.properties[kind]?.const === "shearSheet");
    assert(reference);
    if (!variants.some(row => row.properties[kind]?.const === tag)) {
      const properties = {
        [kind]: { const: tag },
        ...Object.fromEntries(fields.map(key => [key, kind === "recipe" ? { type: "string", minLength: 1 }
          : { type: "number", exclusiveMinimum: 0, ...(key === "bendAngle" ? { exclusiveMaximum: Math.PI } : {}) }])),
        ...(kind === "measure" ? { pose: reference.properties.pose } : {}),
      };
      after = applyEdits(after, modify(after, [...at, -1], { type: "object", properties, additionalProperties: false,
        required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions }));
      json = JSON.parse(after);
      variants = at.reduce((value, key) => value[key], json);
    }
    const accepts = new Ajv({ strict: false }).compile({ oneOf: variants, $defs: json.$defs });
    const candidate = kind === "measure" ? measure : recipe;
    assert(accepts(candidate), JSON.stringify(accepts.errors));
    if (kind === "measure") {
      assert.equal(accepts({ ...candidate, bendAngle: Math.PI }), false);
      assert.equal(accepts({ ...candidate, maxStroke: 0 }), false);
    }
  }
  edits.push({ path, before, after });
}

const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
for (const parent of ["", "📸️snapshot/"]) {
  const graphPath = root + parent + "🔗️.graphql";
  const graph = await readFile(graphPath, "utf8");
  const protoPath = root + parent + "🛰️.proto";
  const proto = await readFile(protoPath, "utf8");
  let graphAfter = graph;
  let protoAfter = proto;
  for (const [name, kind, ordinal] of [["Process3dMeasureRecipe", "recipe", 16], ["Process3dMeasure", "measure", 11]]) {
    const suffix = name + "AirBend";
    if (!graphAfter.includes(`type ${suffix} {`)) {
      const union = graphAfter.split("\n").find(line => line.startsWith(`union ${name} = `));
      const members = fields.map(key => `${key}: ${kind === "recipe" ? "String" : "Binary64Word"}!`).join(" ");
      graphAfter = replace(graphAfter, union, `${union} | ${suffix}`);
      graphAfter += `\ntype ${suffix} { ${kind}: String! ${members}${kind === "measure" ? " pose: Process3dPose!" : ""} }\n`;
    }
    if (!protoAfter.includes(`message ${suffix} {`)) {
      const anchor = protoAfter.split("\n").find(line => line.includes(`${name}ShearSheet shear_sheet =`));
      const members = fields.map((key, index) => `${kind === "recipe" ? "string" : "double"} ${snake(key)} = ${index + 1};`);
      if (kind === "measure") members.push("Process3dPose pose = 8;");
      protoAfter = replace(protoAfter, anchor, `${anchor}\n    ${suffix} air_bend = ${ordinal};`);
      protoAfter += `\nmessage ${suffix} { ${members.join(" ")} }\n`;
    }
  }
  assert.equal(parseGraphQL(graphAfter).definitions.filter(def => def.name?.value === "Process3dMeasureAirBend").length, 1);
  const parsed = protobuf.parse(protoAfter);
  const type = parsed.root.lookupType(`${parsed.package}.Process3dMeasure`);
  assert.equal(type.fields.airBend.id, 11);
  const payload = { airBend: physical };
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push({ path: graphPath, before: graph, after: graphAfter }, { path: protoPath, before: proto, after: protoAfter });
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!tsAfter.includes('measure:"airBend"')) {
  for (const [kind, type] of [["recipe", "Process3dMeasureRecipe"], ["measure", "Process3dMeasure"]]) {
    const anchor = tsAfter.split("\n").find(line => line.startsWith(`export type ${type}=`));
    assert(anchor?.endsWith(";"));
    const fieldsText = fields.map(key => `${key}:${kind === "recipe" ? "string" : "Binary64"}`).join(";");
    tsAfter = replace(tsAfter, anchor, anchor.slice(0, -1) + `|{${kind}:"${tag}";${fieldsText}${kind === "measure" ? ";pose:Process3dPose" : ""}};`);
  }
  const unknownRecipe = 'default:throw Error("Process3d unknown recipe")';
  tsAfter = replace(tsAfter, unknownRecipe, `case"${tag}":return{recipe:"${tag}",${fields.map(key => `${key}:processText(r.${key})`).join(",")}};` + unknownRecipe);
  const unknownMeasure = 'default:throw Error("Process3d unknown measure")';
  tsAfter = replace(tsAfter, unknownMeasure, `case"${tag}":{const dimensions={${fields.map(key => `${key}:parseBinary64(r.${key})`).join(",")}};
    if(!Object.values(dimensions).every(word=>{const value=binary64Value(word);return Number.isFinite(value)&&value>0;})
      || binary64Value(dimensions.bendAngle)>=Math.PI || binary64Value(pose.angle)!==0
      || ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Invalid press-brake air bend");
    return{measure:"${tag}",...dimensions,pose};}` + unknownMeasure);
}
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
const form = { measure: tag, ...Object.fromEntries(fields.map(key => [key, binary64(measure[key])])),
  pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe), recipe);
assert.equal(binary64Value(projected.parseProcess3dMeasure(form).bendAngle), bendAngle);
assert.throws(() => projected.parseProcess3dMeasure({ ...form, bendAngle: binary64(Math.PI) }));
edits.push({ path: tsPath, before: ts, after: tsAfter });

if (apply) {
  for (const { path, before } of edits) assert.equal(await readFile(path, "utf8"), before, path);
  for (const { path, before, after } of edits) {
    if (before === after) continue;
    assert.equal(await readFile(path, "utf8"), before, path);
    await writeFile(path, after);
  }
}
console.log(`${apply ? "Applied" : "Verified prospective"} press-brake air-bend schemas in ${edits.length} projections`);
