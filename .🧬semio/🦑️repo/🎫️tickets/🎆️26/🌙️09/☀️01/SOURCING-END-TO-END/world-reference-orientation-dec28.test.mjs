import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";
import { Group, Vector3 } from "three";
import cases from "./world-reference-orientation-dec28.json" with { type: "json" };

const host = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
const adapter = "🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🖼️reference/🟦️.tsx";
const parse = file => ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const compile = source => ts.transpile(source, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None });
const tree = parse(host); let mapper;
function visit(node) {
  if (ts.isJsxSelfClosingElement(node) && node.tagName.getText(tree) === "WorldReferenceLayer") {
    const prop = node.attributes.properties.find(x => x.name?.getText(tree) === "references");
    mapper = prop.initializer.expression.arguments[0].getText(tree);
  }
  ts.forEachChild(node, visit);
}
visit(tree); assert.ok(mapper);
const map = new Function(compile(`const map = ${mapper};`) + "\nreturn map;")();
const referenceTree = parse(adapter);
function declaration(name) { const fn = referenceTree.statements.find(x => ts.isFunctionDeclaration(x) && x.name?.text === name); assert.ok(fn); return fn.getText(referenceTree).replace(/^export /u, ""); }
const apply = new Function("cadVec3ToThree", compile(declaration("worldReferenceScaleVec") + "\n" + declaration("applyWorldReferencePose")) + "\nreturn applyWorldReferencePose;")(value => value);
for (const row of cases) test(row.name, () => {
  const reference = map(row.reference), group = new Group();
  apply(group, reference);
  const normal = new Vector3(0, 0, 1).applyQuaternion(group.quaternion);
  for (let i = 0; i < 3; i++) assert.ok(Math.abs(normal.getComponent(i) - row.normal[i]) < 1e-12);
  assert.deepEqual(group.position.toArray(), row.reference.origin);
});
