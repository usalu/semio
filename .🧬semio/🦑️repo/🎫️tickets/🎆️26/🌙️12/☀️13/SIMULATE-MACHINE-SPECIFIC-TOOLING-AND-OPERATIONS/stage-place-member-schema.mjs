import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile(root + "💡️inferences/🧪️tests/🧫️cases/member-placement.json", "utf8"));
const [width, depth, height] = fixture.dimensions;
const pose = { position: fixture.cases[0].origin, axis: [0, 0, 1], angle: 0 };
const measure = { measure: "placeMember", width, depth, height, material: "mildSteel", pose };
const dimensions = ["width", "depth", "height"];
const materials = ["concrete", "freshConcrete", "mildSteel", "timber"];
const edits = [];
const replace = (text, old, updated) => {
  assert.equal(text.split(old).length, 2, old);
  return text.replace(old, updated);
};

for (const [file, at] of [
  ["🔣️.json", ["$defs", "Process3dMeasure", "oneOf"]],
  ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", ["properties", "step", "properties", "measure", "oneOf"]],
  ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", ["properties", "newMeasure", "oneOf"]],
]) {
  const name = root + file;
  const before = await readFile(name, "utf8");
  let after = before;
  const list = json => at.reduce((value, key) => value[key], json);
  const variants = list(JSON.parse(before));
  const profile = variants.find(row => row.properties.measure.const === "throughProfile");
  assert(profile);
  if (!variants.some(row => row.properties.measure.const === "placeMember")) {
    const properties = {
      measure: { const: "placeMember" },
      ...Object.fromEntries(dimensions.map(key => [key, { type: "number", exclusiveMinimum: 0 }])),
      material: { enum: materials },
      pose: profile.properties.pose,
    };
    after = applyEdits(before, modify(before, [...at, -1], { type: "object", properties, additionalProperties: false,
      required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
  }
  const json = JSON.parse(after);
  const accepts = new Ajv({ strict: false }).compile({ oneOf: list(json), $defs: json.$defs });
  assert(accepts(measure), JSON.stringify(accepts.errors));
  assert(!accepts({ ...measure, material: "unknown" }));
  assert(!accepts({ ...measure, height: 0 }));
  edits.push([name, before, after]);
}

for (const parent of ["", "📸️snapshot/"]) {
  const graphPath = root + parent + "🔗️.graphql";
  const protoPath = root + parent + "🛰️.proto";
  const graph = await readFile(graphPath, "utf8");
  const proto = await readFile(protoPath, "utf8");
  let graphAfter = graph;
  let protoAfter = proto;
  const name = "Process3dMeasurePlaceMember";
  if (!graphAfter.includes("type " + name + " {")) {
    const union = graph.split("\n").find(line => line.startsWith("union Process3dMeasure = "));
    graphAfter = replace(graph, union, union + " | " + name);
    graphAfter += "\ntype " + name + " { measure: String! width: Binary64Word! depth: Binary64Word! height: Binary64Word! material: Process3dStockMaterial! pose: Process3dPose! }\n";
  }
  if (!protoAfter.includes("message " + name + " {")) {
    const anchor = proto.split("\n").find(line => line.includes("Process3dMeasureThroughProfile through_profile ="));
    protoAfter = replace(proto, anchor, anchor + "\n    " + name + " place_member = 15;");
    protoAfter += "\nmessage " + name + " { double width = 1; double depth = 2; double height = 3; Process3dStockMaterial material = 4; Process3dPose pose = 5; }\n";
  }
  const parsedGraph = parseGraphQL(graphAfter);
  assert(parsedGraph.definitions.some(value => value.name?.value === name));
  const parsedProto = protobuf.parse(protoAfter);
  const type = parsedProto.root.lookupType(parsedProto.package + ".Process3dMeasure");
  assert.equal(type.fields.placeMember.id, 15);
  const materialEnum = parsedProto.root.lookupEnum(parsedProto.package + ".Process3dStockMaterial");
  const steel = Object.entries(materialEnum.values).find(([name]) => name.endsWith("MILD_STEEL"))?.[1];
  assert(steel);
  const payload = { placeMember: { width, depth, height, material: steel, pose } };
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!ts.includes('measure:"placeMember"')) {
  const union = ts.split("\n").find(line => line.startsWith("export type Process3dMeasure="));
  assert(union.endsWith(";"));
  tsAfter = replace(ts, union, union.slice(0, -1) + '|{measure:"placeMember";width:Binary64;depth:Binary64;height:Binary64;material:Process3dStockMaterial;pose:Process3dPose};');
  tsAfter = replace(tsAfter, 'case"throughProfile":return parseThroughProfile(r,pose);', `case"throughProfile":return parseThroughProfile(r,pose);case"placeMember":{
  const width=parseBinary64(r.width),depth=parseBinary64(r.depth),height=parseBinary64(r.height);
  if (![width,depth,height].map(binary64Value).every(v=>Number.isFinite(v)&&v>0) ||
    binary64Value(pose.angle)!==0 || ![...pose.position,...pose.axis].map(binary64Value).every(Number.isFinite)) {
    throw Error("Invalid aligned assembly member");
  }
  const material=oneOf<Process3dStockMaterial>(r.material,${JSON.stringify(materials)},"stock material");
  return{measure:"placeMember",width,depth,height,material,pose};
}`);
}
edits.push([tsPath, ts, tsAfter]);
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const native = { ...measure, width: binary64(width), depth: binary64(depth), height: binary64(height),
  pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasure(native), native);
assert.throws(() => projected.parseProcess3dMeasure({ ...native, width: binary64(0) }));
assert.throws(() => projected.parseProcess3dMeasure({ ...native, material: "unknown" }));

const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " member placement schemas in " + edits.length + " projections");
