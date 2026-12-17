import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile(root + "💡️inferences/🧪️tests/🧫️cases/through-profile-line.json", "utf8"));
const tag = "throughProfile";
const processes = ["plasma", "fiberLaser", "oxyFuel", "abrasiveWaterjet"];
const fields = ["kerf", "nozzleDiameter", "standoff", "maxStandoff", "maxThickness", "maxLength"];
const dimensions = Object.fromEntries(fields.map(key => [key, fixture.operation[key]]));
const [x, y] = fixture.operation.start;
const path = [[0, 0], [fixture.operation.end[0] - x, fixture.operation.end[1] - y]];
const pose = { position: fixture.operation.start, axis: [0, 0, 1], angle: 0 };
const common = { process: "plasma", edgeStart: true };
const recipe = { recipe: tag, ...common, ...Object.fromEntries(fields.map(key => [key, key])) };
const measure = { measure: tag, ...common, ...dimensions, path, pose };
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
    const routed = variants.find(row => row.properties[kind]?.const === "routedPass");
    assert(routed);
    if (!variants.some(row => row.properties[kind]?.const === tag)) {
      const properties = { [kind]: { const: tag }, process: { enum: processes }, edgeStart: { type: "boolean" },
        ...Object.fromEntries(fields.map(key => [key, kind === "recipe" ? { type: "string", minLength: 1 }
          : { type: "number", ...(key === "standoff" ? { minimum: 0 } : { exclusiveMinimum: 0 }) }])),
        ...(kind === "measure" ? { pose: routed.properties.pose, path: routed.properties.path } : {}),
      };
      after = applyEdits(after, modify(after, [...at, -1], { type: "object", properties, additionalProperties: false,
        required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
    }
    const json = JSON.parse(after);
    const accepts = new Ajv({ strict: false }).compile({ oneOf: list(json), $defs: json.$defs });
    const sample = kind === "measure" ? measure : recipe;
    for (const process of processes) assert(accepts({ ...sample, process }), JSON.stringify(accepts.errors));
    assert(!accepts({ ...sample, process: "bladeCut" }));
    if (kind === "measure") assert(!accepts({ ...sample, maxLength: 0 }));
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
  const enumKeys = processes.map(key => snake(key).toUpperCase());
  if (!graphAfter.includes("enum Process3dProfileProcess")) graphAfter += "\nenum Process3dProfileProcess { " + enumKeys.join(" ") + " }\n";
  if (!protoAfter.includes("enum Process3dProfileProcess")) {
    protoAfter += "\nenum Process3dProfileProcess { PROFILE_PROCESS_UNSPECIFIED = 0; "
      + enumKeys.map((key, index) => "PROFILE_PROCESS_" + key + " = " + (index + 1) + ";").join(" ") + " }\n";
  }
  for (const [name, kind, ordinal] of [["Process3dMeasureRecipe", "recipe", 19], ["Process3dMeasure", "measure", 14]]) {
    const suffix = name + "ThroughProfile";
    if (!graphAfter.includes("type " + suffix + " {")) {
      const union = graphAfter.split("\n").find(line => line.startsWith("union " + name + " = "));
      const members = fields.map(key => key + ": " + (kind === "recipe" ? "String" : "Binary64Word") + "!").join(" ");
      graphAfter = replace(graphAfter, union, union + " | " + suffix);
      graphAfter += "\ntype " + suffix + " { " + kind + ": String! process: Process3dProfileProcess! edgeStart: Boolean! " + members
        + (kind === "measure" ? " path: [Process3dRoutePoint!]! pose: Process3dPose!" : "") + " }\n";
    }
    if (!protoAfter.includes("message " + suffix + " {")) {
      const anchor = protoAfter.split("\n").find(line => line.includes(name + "AnnularDrill annular_drill ="));
      const members = fields.map((key, index) => (kind === "recipe" ? "string " : "double ") + snake(key) + " = " + (index + 3) + ";");
      if (kind === "measure") members.push("repeated Process3dRoutePoint path = 9;", "Process3dPose pose = 10;");
      protoAfter = replace(protoAfter, anchor, anchor + "\n    " + suffix + " through_profile = " + ordinal + ";");
      protoAfter += "\nmessage " + suffix + " { Process3dProfileProcess process = 1; bool edge_start = 2; " + members.join(" ") + " }\n";
    }
  }
  assert.equal(parseGraphQL(graphAfter).definitions.filter(def => def.name?.value === "Process3dMeasureThroughProfile").length, 1);
  const parsed = protobuf.parse(protoAfter);
  const type = parsed.root.lookupType(parsed.package + ".Process3dMeasure");
  assert.equal(type.fields.throughProfile.id, 14);
  const payload = { throughProfile: { ...dimensions, process: 1, edgeStart: true, path: path.map(([x, y]) => ({ x, y })), pose } };
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!tsAfter.includes('measure:"throughProfile"')) {
  const material = 'export type Process3dAnnularMaterial=';
  tsAfter = replace(tsAfter, material, 'export type Process3dProfileProcess=' + processes.map(value => JSON.stringify(value)).join("|") + ";\n" + material);
  for (const [kind, type] of [["recipe", "Process3dMeasureRecipe"], ["measure", "Process3dMeasure"]]) {
    const anchor = tsAfter.split("\n").find(line => line.startsWith("export type " + type + "="));
    assert(anchor?.endsWith(";"));
    const members = fields.map(key => key + ":" + (kind === "recipe" ? "string" : "Binary64")).join(";");
    tsAfter = replace(tsAfter, anchor, anchor.slice(0, -1) + '|{' + kind + ':"' + tag + '";process:Process3dProfileProcess;edgeStart:boolean;' + members
      + (kind === "measure" ? ";path:Process3dRoutePath;pose:Process3dPose" : "") + "};");
  }
  const parseProcess = 'oneOf<Process3dProfileProcess>(r.process,' + JSON.stringify(processes) + ',"through-profile process")';
  const unknownRecipe = 'default:throw Error("Process3d unknown recipe")';
  tsAfter = replace(tsAfter, unknownRecipe, 'case"throughProfile":{if(typeof r.edgeStart!=="boolean")throw Error("Invalid edge start");return{recipe:"throughProfile",process:'
    + parseProcess + ',edgeStart:r.edgeStart,' + fields.map(key => key + ":processText(r." + key + ")").join(",") + "};}" + unknownRecipe);
  const unknownMeasure = 'default:throw Error("Process3d unknown measure")';
  tsAfter = replace(tsAfter, unknownMeasure, 'case"throughProfile":return parseThroughProfile(r,pose);' + unknownMeasure);
  const type = 'export function parseProcess3dMeasure(v:unknown):Process3dMeasure{';
  tsAfter = replace(tsAfter, type, `function parseThroughProfile(r:Record<string,unknown>,pose:Process3dPose):Process3dMeasure{
  const process=${parseProcess};
  if(typeof r.edgeStart!=="boolean")throw Error("Invalid edge start");
  const dimensions={${fields.map(key => key + ":parseBinary64(r." + key + ")").join(",")}};
  const points=processArray(r.path);
  if(points.length!==2)throw Error("Through-profile path requires two points");
  const path:Process3dRoutePath=[routePoint(points[0]),routePoint(points[1])];
  const start=path[0].map(binary64Value),end=path[1].map(binary64Value);
  if(!Object.entries(dimensions).every(([key,word])=>{const n=binary64Value(word);return Number.isFinite(n)&&(key==="standoff"?n>=0:n>0);})
    || binary64Value(dimensions.standoff)>binary64Value(dimensions.maxStandoff) || binary64Value(pose.angle)!==0
    || start.some(value=>value!==0) || end.every(value=>value===0) || !end.every(Number.isFinite)
    || ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Invalid through-profile pass");
  return{measure:"throughProfile",process,edgeStart:r.edgeStart,...dimensions,path,pose};
}
` + type);
}
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const form = { measure: tag, ...common, ...Object.fromEntries(fields.map(key => [key, binary64(measure[key])])),
  path: path.map(point => point.map(binary64)), pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
for (const process of processes) {
  assert.deepEqual(projected.parseProcess3dMeasureRecipe({ ...recipe, process }), { ...recipe, process });
  assert.deepEqual(projected.parseProcess3dMeasure({ ...form, process }), { ...form, process });
}
assert.throws(() => projected.parseProcess3dMeasure({ ...form, maxLength: binary64(0) }));
assert.throws(() => projected.parseProcess3dMeasure({ ...form, edgeStart: "true" }));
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
console.log((apply ? "Applied" : "Verified prospective") + " through-profile schemas in " + edits.length + " projections");
