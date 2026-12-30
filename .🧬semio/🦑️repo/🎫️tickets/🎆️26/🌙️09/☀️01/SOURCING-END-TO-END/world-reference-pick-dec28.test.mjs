import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";
import cases from "./world-reference-pick-dec28.json" with { type: "json" };
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";
const parse = file => ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true, file.endsWith("tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
const transpile = text => ts.transpile(text, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None });
const getFn = (file, name) => { const tree = parse(file), item = tree.statements.find(x => ts.isFunctionDeclaration(x) && x.name?.text === name); assert.ok(item); return item.getText(tree).replace(/^export /u, ""); };
const target = getFn(root + "/🔗️instance-selection/🟦️.ts", "world3dMarkerInteractionTarget");
const args = getFn(root + "/🖱️interaction-domain-args/🟦️.ts", "world3dSelectionActionArgs");
const tree = parse(root + "/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts"); let callback;
function visit(node) { if (ts.isVariableDeclaration(node) && node.name.getText(tree) === "handleReferenceSelect") callback = node.initializer.arguments[0].getText(tree); ts.forEachChild(node, visit); }
visit(tree); assert.ok(callback);
const make = new Function("references", "dispatch", "interactionDomainId", "node", "selectionMode", "paneSuffixFromSurfaceId", "WORLD3D_DEFAULT_MARKER_GRANULARITY", transpile(target + "\n" + args + "\nconst callback = " + callback + ";") + "\nreturn callback;");
const hostTree = parse(root + "/🟦️.tsx"); let mapper;
function findMapper(node) { if (ts.isJsxSelfClosingElement(node) && node.tagName.getText(hostTree) === "WorldReferenceLayer") mapper = node.attributes.properties.find(x => x.name?.getText(hostTree) === "references").initializer.expression.arguments[0].getText(hostTree); ts.forEachChild(node, findMapper); }
findMapper(hostTree); assert.ok(mapper);
const map = new Function(transpile("const map = " + mapper + ";") + "\nreturn map;")();
test("the mounted reference layer routes activity to its viewport overlay", () => {
  const props = name => {
    let found;
    const visit = node => {
      if (ts.isJsxSelfClosingElement(node) && node.tagName.getText(hostTree) === name) found = node.attributes.properties;
      ts.forEachChild(node, visit);
    };
    visit(hostTree);
    return new Map(found?.map(prop => [prop.name?.getText(hostTree), prop.initializer?.expression?.getText(hostTree)]));
  };
  assert.equal(props("WorldReferenceLayer").get("onTextureActivity"), "referenceTextures.report");
  assert.equal(props("WorldReferenceTextureStatus").get("activities"), "referenceTextures.activities");
});
for (const row of cases) test(row.name, () => {
  const calls = [], reference = { url: "blob:photo", origin: [0, 0, 0], ...row.reference };
  const mapped = map(reference);
  assert.equal(mapped.pickWhenLocked, reference.pickWhenLocked);
  make([reference], (action, data) => calls.push({ action, data }), row.noDomain ? undefined : "domain", { surfaceId: "surface" }, "mesh", x => x, { reference: "reference" })(reference.id);
  if (row.noDispatch) return assert.deepEqual(calls, []);
  if (row.noDomain) { assert.equal(calls.length, 1); assert.equal(calls[0].action, row.expectedAction); return; }
  assert.equal(calls.length, 1); assert.equal(calls[0].action, "interactionSelect");
  assert.deepEqual(JSON.parse(calls[0].data.targets), row.targets);
  assert.equal(calls[0].data.merge, "replace");
});

test("Sourcing photo projection explicitly opts in while remaining locked", () => {
  const source = readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/📷️photos/🦀️.rs", "utf8");
  const projection = source.slice(source.indexOf("pub fn photo_references"));
  assert.match(projection, /\("locked"\.into\(\), DslValue::Bool\(true\)\)/u);
  assert.match(projection, /\("pickWhenLocked"\.into\(\), DslValue::Bool\(true\)\)/u);
});
