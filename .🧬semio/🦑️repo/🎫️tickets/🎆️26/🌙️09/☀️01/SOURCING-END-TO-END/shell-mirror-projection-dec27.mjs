import ts from "typescript";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema");
const mirrorPath = resolve("🧰️framework/🔨️modules/🐚️shell/🤖️generated/🟦️.ts");
const schema = JSON.parse(readFileSync(resolve(root, "🔣️.json"), "utf8"));
const registry = readFileSync(resolve(root, "🦀️.rs"), "utf8");
const before = readFileSync(mirrorPath, "utf8");
const table = registry.split("pub const TYPES: &[SchemaExport] = &[").at(1)?.split("\n    ];").at(0);
assert(table);
const rows = [...table.matchAll(/SchemaExport\s*\{\s*name:\s*"([A-Za-z0-9_]+)",\s*version:\s*(\d+),\s*typescript:\s*r##"([\s\S]*?)"##,?\s*\}/gu)];
assert.equal(rows.length, (table.match(/SchemaExport\s*\{/gu) ?? []).length);
assert(rows.length > 0);
const names = rows.map(([, name]) => name);
assert.equal(new Set(names).size, names.length);
assert.deepEqual([...names].sort(), Object.keys(schema.$defs).sort());
assert.equal(schema.$schema, "http://json-schema.org/draft-07/schema#");
assert.equal(schema.$id, "https://json.schemas.assets.semio-tech.com/os/shell/component.json");
for (const [, name, version, statement] of rows) {
  assert(Number(version) > 0);
  assert(statement.startsWith(`export type ${name}`));
}
const header = registry.match(/let mut output = String::from\((".*")\);/u)?.[1];
assert(header);
const candidate = JSON.parse(header) + rows.map(([, , , declaration]) => declaration + "\n\n").join("");
const source = ts.createSourceFile(mirrorPath, candidate, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
assert.deepEqual(source.parseDiagnostics, []);
assert.deepEqual(source.statements.map(node => {
  assert(ts.isTypeAliasDeclaration(node));
  return node.name.text;
}), names);
const digest = value => createHash("sha256").update(value).digest("hex");
const output = process.argv[2];
assert(output);
writeFileSync(output, candidate);
console.log({ before: digest(before), candidate: digest(candidate), exports: names.length, changed: before !== candidate });
