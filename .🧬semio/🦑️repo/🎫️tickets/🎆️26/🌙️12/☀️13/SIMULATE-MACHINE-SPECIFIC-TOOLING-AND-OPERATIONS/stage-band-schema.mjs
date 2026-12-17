import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(await readFile(root + "💡️inferences/🧪️tests/🧫️cases/band-saw-curve.json", "utf8"));
const tag = "bandSawCurve";
const fields = ["kerf", "bladeWidth", "minimumRadius", "throatDepth", "maxCutHeight"];
const recipe = { recipe: tag, ...Object.fromEntries(fields.map(key => [key, key])) };
const dimensions = Object.fromEntries(fields.map((key, index) => [key, fixture.blade[["kerf", "width", "minimumRadius", "throat", "maxHeight"][index]]]));
const [x, y] = fixture.points[0];
const path = fixture.points.map(([px, py]) => [px - x, py - y]);
const pose = { position: [x, y, fixture.stock.max[2]], axis: [0, 0, 1], angle: 0 };
const measure = { measure: tag, ...dimensions, path, pose };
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
      const properties = { [kind]: { const: tag },
        ...Object.fromEntries(fields.map(key => [key, kind === "recipe" ? { type: "string", minLength: 1 } : { type: "number", exclusiveMinimum: 0 }])),
        ...(kind === "measure" ? { pose: routed.properties.pose, path: { ...routed.properties.path, minItems: 3, maxItems: 3 } } : {}),
      };
      after = applyEdits(after, modify(after, [...at, -1], { type: "object", properties, additionalProperties: false,
        required: Object.keys(properties) }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
    }
    const json = JSON.parse(after);
    const accepts = new Ajv({ strict: false }).compile({ oneOf: list(json), $defs: json.$defs });
    assert(accepts(kind === "measure" ? measure : recipe), JSON.stringify(accepts.errors));
    if (kind === "measure") {
      assert(!accepts({ ...measure, path: path.slice(1) }));
      assert(!accepts({ ...measure, kerf: 0 }));
    }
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
  for (const [name, kind, ordinal] of [["Process3dMeasureRecipe", "recipe", 17], ["Process3dMeasure", "measure", 12]]) {
    const suffix = name + "BandSawCurve";
    if (!graphAfter.includes("type " + suffix + " {")) {
      const union = graphAfter.split("\n").find(line => line.startsWith("union " + name + " = "));
      const members = fields.map(key => key + ": " + (kind === "recipe" ? "String" : "Binary64Word") + "!").join(" ");
      graphAfter = replace(graphAfter, union, union + " | " + suffix);
      graphAfter += "\ntype " + suffix + " { " + kind + ": String! " + members + (kind === "measure" ? " path: [Process3dRoutePoint!]! pose: Process3dPose!" : "") + " }\n";
    }
    if (!protoAfter.includes("message " + suffix + " {")) {
      const anchor = protoAfter.split("\n").find(line => line.includes(name + "AirBend air_bend ="));
      const members = fields.map((key, index) => (kind === "recipe" ? "string " : "double ") + snake(key) + " = " + (index + 1) + ";");
      if (kind === "measure") members.push("repeated Process3dRoutePoint path = 6;", "Process3dPose pose = 7;");
      protoAfter = replace(protoAfter, anchor, anchor + "\n    " + suffix + " band_saw_curve = " + ordinal + ";");
      protoAfter += "\nmessage " + suffix + " { " + members.join(" ") + " }\n";
    }
  }
  assert.equal(parseGraphQL(graphAfter).definitions.filter(def => def.name?.value === "Process3dMeasureBandSawCurve").length, 1);
  const parsed = protobuf.parse(protoAfter);
  const type = parsed.root.lookupType(parsed.package + ".Process3dMeasure");
  assert.equal(type.fields.bandSawCurve.id, 12);
  const payload = { bandSawCurve: { ...dimensions, path: path.map(([x, y]) => ({ x, y })), pose } };
  assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
  edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readFile(tsPath, "utf8");
let tsAfter = ts;
if (!tsAfter.includes('measure:"bandSawCurve"')) {
  for (const [kind, type] of [["recipe", "Process3dMeasureRecipe"], ["measure", "Process3dMeasure"]]) {
    const anchor = tsAfter.split("\n").find(line => line.startsWith("export type " + type + "="));
    assert(anchor?.endsWith(";"));
    const members = fields.map(key => key + ":" + (kind === "recipe" ? "string" : "Binary64")).join(";");
    tsAfter = replace(tsAfter, anchor, anchor.slice(0, -1) + "|" + '{' + kind + ':"' + tag + '";' + members
      + (kind === "measure" ? ";path:[Process3dRoutePoint,Process3dRoutePoint,Process3dRoutePoint];pose:Process3dPose" : "") + "};");
  }
  const unknownRecipe = 'default:throw Error("Process3d unknown recipe")';
  tsAfter = replace(tsAfter, unknownRecipe, 'case"bandSawCurve":return{recipe:"bandSawCurve",'
    + fields.map(key => key + ":processText(r." + key + ")").join(",") + "};" + unknownRecipe);
  const unknownMeasure = 'default:throw Error("Process3d unknown measure")';
  tsAfter = replace(tsAfter, unknownMeasure, 'case"bandSawCurve":return parseBandSawCurve(r,pose);' + unknownMeasure);
  const type = 'export function parseProcess3dMeasure(v:unknown):Process3dMeasure{';
  tsAfter = replace(tsAfter, type, `function parseBandSawCurve(r:Record<string,unknown>,pose:Process3dPose):Process3dMeasure{
  const points=processArray(r.path);
  if(points.length!==3)throw Error("Band saw requires three contour points");
  const path:[Process3dRoutePoint,Process3dRoutePoint,Process3dRoutePoint]=[routePoint(points[0]),routePoint(points[1]),routePoint(points[2])];
  const dimensions={${fields.map(key => key + ":parseBinary64(r." + key + ")").join(",")}};
  const [origin,mid,end]=path.map(point=>point.map(binary64Value));
  const [ax,ay,bx,by]=[...mid!,...end!];
  const scale=Math.max(Math.abs(ax!),Math.abs(ay!),Math.abs(bx!),Math.abs(by!));
  const determinant=2*((ax!/scale)*(by!/scale)-(ay!/scale)*(bx!/scale));
  const [kerf,width]=[dimensions.kerf,dimensions.bladeWidth].map(binary64Value);
  if(!Object.values(dimensions).every(word=>{const value=binary64Value(word);return Number.isFinite(value)&&value>0;})
    || width!<=kerf! || origin!.some(value=>value!==0) || !Number.isFinite(determinant) || Math.abs(determinant)<=64*Number.EPSILON
    || binary64Value(pose.angle)!==0 || ![...pose.position,...pose.axis].every(word=>Number.isFinite(binary64Value(word))))throw Error("Invalid band saw contour");
  return{measure:"bandSawCurve",...dimensions,path,pose};
}
` + type);
}
const scalar = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalar));
const projected = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const form = { measure: tag, ...Object.fromEntries(fields.map(key => [key, binary64(measure[key])])),
  path: path.map(point => point.map(binary64)), pose: { angle: binary64(0), position: pose.position.map(binary64), axis: pose.axis.map(binary64) } };
assert.deepEqual(projected.parseProcess3dMeasureRecipe(recipe), recipe);
assert.deepEqual(projected.parseProcess3dMeasure(form), form);
assert.throws(() => projected.parseProcess3dMeasure({ ...form, path: [form.path[0], form.path[1], form.path[1]] }));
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
console.log((apply ? "Applied" : "Verified prospective") + " band-saw contour schemas in " + edits.length + " projections");
