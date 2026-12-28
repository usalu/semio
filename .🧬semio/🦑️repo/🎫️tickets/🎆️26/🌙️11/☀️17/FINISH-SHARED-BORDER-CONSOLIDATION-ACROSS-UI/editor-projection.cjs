const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const source = "🧰️framework/🔨️modules/🧬️schema/📽️projection/🦀️.rs";
const target = "🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts";
const read = file => fs.readFileSync(file, "utf8");
const manifest = read(source);
const header = JSON.parse(manifest.match(/let mut output = String::from\((.*)\);/)[1]);
const modules = new Map(Array.from(manifest.matchAll(/#\[path = "([^"]+)"\]\s+mod (\w+);/g), ([, file, name]) => [name, path.resolve(path.dirname(source), file)]));
const order = Array.from(manifest.match(/&concat.*?\(&\[(.*?)\]\)/)[1].matchAll(/(\w+)::ROWS/g), ([, name]) => name);
assert.equal(order.length, modules.size);
const declarations = order.flatMap(name => {
  const contents = read(modules.get(name));
  const rows = Array.from(contents.matchAll(/typescript:\s*r####"([\s\S]*?)"####/g), ([, body]) => body);
  assert.equal(rows.length, contents.match(/name: "[A-Za-z0-9_]+",\s+version:/g).length);
  return rows;
});
const output = header + declarations.join("\n\n") + "\n";
const syntax = ts.createSourceFile(target, output, ts.ScriptTarget.Latest);
assert.deepEqual(syntax.parseDiagnostics.map(d => d.messageText), []);
if (process.argv.includes("--emit")) fs.writeFileSync(target, output);
assert.ok(read(target) === output, "schema projection does not match the checked-in manifest");
console.log(declarations.length, "owned declarations,", Buffer.byteLength(output), "bytes identical");
for (const line of read("🧰️framework/🔨️modules/🧬️schema/📽️projection/🧪️tests/editor-fields.tsv").trim().split(/\r?\n/)) {
  const [owner, field, presence, type] = line.split("\t");
  const optional = presence === "optional";
  const shape = syntax.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === owner).type;
  const property = shape.members.find(node => node.name.text === field);
  assert.ok(property, owner + "." + field);
  assert.equal(!!property.questionToken, optional);
  assert.equal(property.type.getText(syntax), type);
}
