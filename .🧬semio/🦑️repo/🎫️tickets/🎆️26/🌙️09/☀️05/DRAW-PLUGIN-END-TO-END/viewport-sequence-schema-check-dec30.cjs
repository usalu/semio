const assert = require("node:assert/strict");
const fs = require("node:fs"), ts = require("typescript"), Ajv = require("ajv");
const p = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/";
const schema = JSON.parse(fs.readFileSync(p + "🫧️transient/🧬️schema/🔣️.json"));
const fixture = JSON.parse(fs.readFileSync(p + "🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json"));
const source = fs.readFileSync(p + "🫧️transient/🧬️schema/🟦️.ts", "utf8");
const output = ts.transpileModule(source, {compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText;
const loaded = {exports:{}}; Function("exports","module",output)(loaded.exports,loaded);
const parse = loaded.exports.parseDrawingCanvasWindowTransient, valid = new Ajv().compile(schema);
for (const value of [fixture.baseTransient,fixture.nextTransient,fixture.transientMutation.transient]) { assert.equal(valid(value),true,JSON.stringify(valid.errors)); assert.deepEqual(parse(value),value); }
for (const sequence of [-1, 0.5, 9007199254740992, null, "1"]) {const value={...fixture.baseTransient,viewportSequence:sequence};assert.equal(valid(value),false);assert.throws(()=>parse(value));}
const missing={...fixture.baseTransient};delete missing.viewportSequence;assert.equal(valid(missing),false);assert.throws(()=>parse(missing));
console.log("actual schema/TS parser agree on fixture and invalid viewport sequences");

const protobuf = require("protobufjs");
const parsed = protobuf.parse(fs.readFileSync(p + "🫧️transient/🧬️schema/🛰️.proto", "utf8"));
const wire = parsed.root.lookupType("semio.app.drawing.drawing.canvas_window_transient.DrawingCanvasWindowTransient");
assert.equal(wire.fields.viewportSequence.type, "uint64");
assert.equal(wire.fields.viewportMeasurement.type, "DrawingCanvasViewportMeasurement");
for(const viewportMeasurement of [null,{cssWidth:800,cssHeight:600,dpr:2}]) {
  const original = {...fixture.baseTransient,viewportSequence:9007199254740991,viewportMeasurement};
  const decoded = wire.toObject(wire.decode(wire.encode(wire.fromObject(original)).finish()),{longs:Number,defaults:true});
  assert.equal(decoded.viewportSequence,original.viewportSequence);
  assert.deepEqual(decoded.viewportMeasurement,viewportMeasurement);
}
console.log("protobufjs validates optional viewport and safe-integer sequence roundtrip");

const graphql = require("graphql");
const ast = graphql.parse(fs.readFileSync(p + "🫧️transient/🧬️schema/🔗️.graphql", "utf8"));
const gql = graphql.buildASTSchema(ast);
const fields = gql.getType("DrawingCanvasWindowTransient").getFields();
assert.equal(String(fields.viewportSequence?.type), "UInt64!");
assert.equal(String(fields.viewportMeasurement?.type), "DrawingCanvasViewportMeasurement");
const measurement = gql.getType("DrawingCanvasViewportMeasurement").getFields();
for(const key of ["cssWidth","cssHeight","dpr"]) assert.equal(String(measurement[key].type),"Float!");
console.log("GraphQL SDL parses with nullable measurement and UInt64 sequence");
