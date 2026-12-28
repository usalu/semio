import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";
const [authority, mirror] = process.argv.slice(2);
const schema = JSON.parse(readFileSync(authority, "utf8"));
const source = ts.createSourceFile("shell.ts", mirror.startsWith("base64:") ? Buffer.from(mirror.slice(7), "base64").toString("utf8") : readFileSync(mirror, "utf8"), ts.ScriptTarget.Latest);
const types = new Map(source.statements.filter(ts.isTypeAliasDeclaration).map(node => [node.name.text, node.type]));
assert.deepEqual([...types.keys()].sort(), Object.keys(schema.$defs).sort());
let objects = 0;
for (const [name, shape] of types) {
  const definition = schema.$defs[name];
  if (!definition.properties || !ts.isTypeLiteralNode(shape)) continue;
  const members = shape.members.filter(ts.isPropertySignature);
  assert.deepEqual(members.map(member => member.name.text).sort(), Object.keys(definition.properties).sort(), name+" fields");
  assert.deepEqual(members.filter(member => !member.questionToken).map(member => member.name.text).sort(),
    [...(definition.required ?? [])].sort(), name+" required fields");
  ++objects;
}
console.log(types.size+" Shell types and "+objects+" object field projections matched");
