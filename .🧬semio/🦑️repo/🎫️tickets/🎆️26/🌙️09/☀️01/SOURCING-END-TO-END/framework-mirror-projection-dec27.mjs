import ts from "typescript";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";

const root = resolve("🧰️framework/🔨️modules/🧬️schema/📽️projection");
const mirror = resolve("🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts");
const registry = readFileSync(resolve(root, "🦀️.rs"), "utf8");
const modules = [...registry.matchAll(/#\[path = "([^"]+)"\]\s*mod rows_[a-z_]+;/gu)].map(match => match[1]);
assert.equal(modules.length, 3);
const rows = modules.flatMap(module => {
  const source = readFileSync(resolve(root, module), "utf8");
  const declarations = [...source.matchAll(/SchemaMetadata\s*\{\s*name:\s*"([A-Za-z0-9_]+)",\s*version:\s*(\d+),\s*typescript:\s*r####"([\s\S]*?)"####,?\s*\}/gu)];
  assert.equal(declarations.length, (source.match(/SchemaMetadata\s*\{/gu) ?? []).length);
  return declarations;
});
assert(rows.length > 100);
const names = rows.map(([, name]) => name);
assert.equal(new Set(names).size, names.length);
for (const [, name, version, statement] of rows) {
  assert(Number(version) > 0);
  assert(statement.includes(`export type ${name}`) || statement.includes(`export interface ${name}`));
}
const header = registry.match(/let mut output = String::from\((".*")\);/u)?.[1];
assert(header);
const candidate = JSON.parse(header) + rows.map(([, , , declaration]) => declaration).join("\n\n") + "\n";
const source = ts.createSourceFile(mirror, candidate, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
assert.deepEqual(source.parseDiagnostics, []);
const exports = source.statements.filter(node => ts.isTypeAliasDeclaration(node) || ts.isInterfaceDeclaration(node)).map(node => node.name.text);
assert(names.every(name => exports.includes(name)));
const digest = value => createHash("sha256").update(value).digest("hex");
const output = process.argv[2];
assert(output);
writeFileSync(output, candidate);
console.log({ before: digest(readFileSync(mirror, "utf8")), candidate: digest(candidate), exports: names.length });
