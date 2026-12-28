const fs = require("node:fs");
const assert = require("node:assert/strict");
const ts = require("typescript");
const Ajv = require("ajv/dist/2020");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/";
const cases = JSON.parse(fs.readFileSync(root + "🧪️tests/🧫️fixtures/🖱️input-contract/📷️ownership.json", "utf8")).filter(row => row.name === "undeclared" || row.name === "owned-view");
const validate = new Ajv().compile({type:"array", minItems:2, items:{type:"object", required:["name","own","other","app","allowed"], additionalProperties:false, properties:{name:{type:"string"}, own:{type:"array"}, other:{type:"array"}, app:{type:"array"}, allowed:{type:"boolean"}}}});
assert.equal(validate(cases), true);
assert.deepEqual(cases.map(row => row.allowed), [false, true]);
function check(path) {
  const source = ts.createSourceFile(path, fs.readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  assert.equal(source.parseDiagnostics.length, 0);
  const effects = [];
  function visit(node) { if (ts.isCallExpression(node) && node.expression.getText(source) === "useEffect") effects.push(node.getText(source)); ts.forEachChild(node, visit); }
  visit(source);
  const asked = effects.find(x => x.includes("onCameraAskedV1("));
  const covered = effects.find(x => x.includes("documentSwitchesV1.subscribe("));
  return Boolean(asked && covered && /if\s*\(\s*!cameraSync\s*\)\s*return/.test(asked) && /cameraSyncRef\.current\s*&&\s*cameraRef\.current/.test(asked) && /covered\s*&&\s*!now\s*&&\s*cameraSyncRef\.current/.test(covered));
}
const old = require("node:path").join(process.argv[2] ?? ".", root, "🔶️scene/🟦️.tsx");
assert.equal(check(old), false, "captured predecessor must expose unguarded callbacks");
assert.equal(check(root + "🔶️scene/🟦️.tsx"), true, "live callbacks must use camera ownership");
console.log(`TypeScript AST predecessor red / live green; Ajv validated ${cases.length} neutral cases`);
