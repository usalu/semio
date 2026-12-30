/** 🧭️ Locates unresolved lexical bindings in actual emitted browser modules. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile, readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const require = createRequire(import.meta.url);
const { parse } = require("espree");
const { analyze } = require("eslint-scope");
const [site, expectedMissing] = process.argv.slice(2);
assert.ok(site, "Pass a built site directory and optionally a known missing browser identifier");
const libDir = dirname(require.resolve("typescript"));
const ambient = new Set(["Infinity", "NaN", "undefined", "globalThis"]);
for (const name of (await readdir(libDir)).filter(name => /^lib\.(?:es|dom|webworker).*\.d\.ts$/u.test(name))) {
  const declarations = await readFile(join(libDir, name), "utf8");
  for (const match of declarations.matchAll(/^declare (?:var|const|function|class) ([\w$]+)/gmu)) ambient.add(match[1]);
}
const assets = resolve(site, "assets");
const reports = [];
for (const file of (await readdir(assets)).filter(name => name.endsWith(".js"))) {
  const source = await readFile(join(assets, file), "utf8");
  const syntax = parse(source, { ecmaVersion: "latest", sourceType: "module", range: true });
  const scope = analyze(syntax, { ecmaVersion: 2024, sourceType: "module", impliedStrict: true, ignoreEval: true, optimistic: true });
  const references = new Map();
  for (const { identifier } of scope.globalScope.through) {
    if (ambient.has(identifier.name) || references.has(identifier.name)) continue;
    const [start, end] = identifier.range;
    references.set(identifier.name, { start, source: source.slice(Math.max(start - 72, 0), end + 72) });
  }
  reports.push({ file, unresolved: Object.fromEntries([...references].sort(([a], [b]) => a.localeCompare(b))) });
  globalThis.gc?.();
}
if (expectedMissing) assert.ok(reports.some(report => Object.hasOwn(report.unresolved, expectedMissing)), expectedMissing);
console.log(JSON.stringify(reports.map(({ file, unresolved }) => ({
  file, identifiers: Object.keys(unresolved),
  applicationBindings: Object.fromEntries(Object.entries(unresolved).filter(([name]) => /^[a-z][a-z]+[A-Z].{4,}$/u.test(name) &&
    !["webkitAudioContext", "mozRTCPeerConnection", "__REACT_DEVTOOLS_GLOBAL_HOOK__"].includes(name))),
}))));
