import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";

const require = createRequire(join(process.cwd(), "package.json"));
const ts: typeof import("typescript") = require("typescript");
const esbuild: typeof import("esbuild") = require("esbuild");
const directory = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const owner = directory + "/📏️decision/🟦️.ts";
const stage = join(import.meta.dirname, "🗑️generated", "le");
const file = join(stage, "tree", owner);
const source = await readFile(file, "utf8");
const manifest = JSON.parse(await readFile(join(stage, "stage.json"), "utf8"));
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
assert.equal(sha(source), manifest.bases[owner]);
assert.equal(await readFile(owner, "utf8"), source);
const parsed = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true);
const name = "describeHostHolderCommandV1";
const declarations = parsed.statements.filter(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
assert.equal(declarations.length, 3);

assert.throws(() => esbuild.transformSync(source, { loader: "ts" }), /Multiple exports|already been declared/u);
const fixture = JSON.parse(await readFile(join(directory, "🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json"), "utf8"));
assert.equal(fixture.commands.length, 11);
const functionText = declarations[0]!.getText(parsed).replace(/^export /u, "");
const exportsText = esbuild.transformSync(functionText, { loader: "ts" }).code;
const verified = new Function(exportsText + "\nreturn " + name)();
for (const row of fixture.commands) {
  const value = verified(row.command, row.repository ?? fixture.repository, row.home ?? fixture.home);
  assert.equal(value, row.shown, row.name);
  assert(!value.includes("hunter2"), row.name);
}

let candidate = source;
for (const node of declarations.slice(1).reverse()) candidate = candidate.slice(0,node.getFullStart()) + candidate.slice(node.end);
if (candidate.split(/\bposix\b/u).length === 2) candidate = candidate.replace('import {posix} from "node:path";\n', "");
const restored = ts.createSourceFile(file, candidate, ts.ScriptTarget.Latest, true);
assert.equal(restored.statements.filter(node => ts.isFunctionDeclaration(node) && node.name?.text === name).length, 1);
assert.ok(esbuild.transformSync(candidate, { loader: "ts" }).code);
assert.equal(await readFile(owner, "utf8"), source);
assert.equal(await readFile(file, "utf8"), source);
await writeFile(file, candidate);
console.log(JSON.stringify({ cases:fixture.commands.length, before:sha(source), after:sha(candidate), duplicateExportsRemoved:2 }));
