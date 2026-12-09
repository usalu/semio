import { readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
const ROOT = "/Users/ueli/Documents/semio/";
const L = ROOT + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const D = L + "🔍️discovery/";
const { classifyPackageSource, classifyPackageSourceDisposition } = await import(D + "🏷️package-source-classification/🟦️.ts");
const taxonomy = JSON.parse(readFileSync(L + "🔣️taxonomy.json", "utf8"));
const grammars = taxonomy.packageGlueGrammar;
const out = process.argv[2];
const tracked = execFileSync("git", ["ls-files", "-z", "--cached", "--others", "--exclude-standard"], { cwd: ROOT, maxBuffer: 1 << 30 }).toString().split("\0").filter(Boolean).filter((path) => !path.startsWith(".🧬semio") && path.includes("/📦️packages/"));
const extensions = { rust: [".rs"], typescript: [".ts", ".tsx"], javascript: [".js", ".mjs", ".cjs"], go: [".go"], python: [".py"], dotnet: [".cs"], "c-cpp": [".c", ".cc", ".cpp", ".h", ".hpp"], tex: [".tex", ".sty"], css: [".css"] };
const pick = (analyzer, count) => {
  const rows = tracked.filter((path) => extensions[analyzer].some((extension) => path.endsWith(extension)));
  const chosen = [];
  for (let index = 0; index < rows.length && chosen.length < count; index += Math.max(1, Math.floor(rows.length / count))) {
    let text;
    try { text = readFileSync(ROOT + rows[index], "utf8"); } catch { continue; }
    if (text.length <= 16_000) chosen.push(text);
  }
  return chosen;
};
const synthetic = {
  rust: ["", "// only a comment\n", "pub mod a;\npub use a::B;\n", "#[path = \"x/🦀️.rs\"]\nmod x;\n", "pub struct A;\n", "fn main() { run() }\n", "fn main() { let x = 1; run(x) }\n", "semio_plugin::plugin_exports!(a::B, c);\n", "semio_plugin::plugin_exports!(1 + 2);\n", "inventory::submit! { Thing::new(&A) }\n", "foo!(bar);\n", "pub type A = u8;\n", "#[cfg(x)]\npub type A = u8;\nmod z;\n", "mod a {\n pub use b::c;\n}\n", "fn broken( {\n", "let s = 'a';\nconst X: u8 = 1;\n", "fn f<'a>(x: &'a str) { g(x) }\n", "#[proc_macro]\npub fn m(i: T) -> T { build(i) }\n", "include!(\"x.rs\");\nmod q;\n", "unsafe extern crate c;\nmod d;\n", "r#\"string\"#;\n"],
  typescript: ["", "export * from \"./a.ts\";\n", "import { a } from \"./a.ts\";\nexport function f() { return a(); }\n", "import { a } from \"./a.ts\";\nexport function f() { const x = 1; return a(x); }\n", "export class A {}\n", "export interface I { x: number }\n", "export type { T } from \"./t.ts\";\n", "export type T = string;\n", "export default { a: 1 };\n", "import x from \"./x.ts\";\nexport default x;\n", "import { register } from \"./r.ts\";\nregister(a);\n", "module.exports = require(\"./x\");\n", "const a = 1;\n", "export const f = (): void => { go(); };\n", "import a from \"a\";\nexport const f = () => {\n  return a();\n};\n", "/* unclosed\nexport {};\n", "import { x } from \"./x\";\nx();\nx();\n", "export { a } from \"./a\";\nexport * as b from \"./b\";\n", "import \"./side.ts\";\n", "<div/>;\nexport {};\n", "import { C } from \"c\";\nexport function R() { return <C />; }\n"],
  javascript: ["", "export * from \"./a.js\";\n", "const a = 1;\n", "module.exports = require(\"./x.js\");\n", "Object.assign(module.exports, require(\"./x.js\"));\n", "import { a } from \"./a.js\";\nexport function f() { return a(); }\n"],
  go: ["", "package a\n", "package a\nimport \"x\"\n", "package a\nimport (\n \"x\"\n)\nfunc main() { x.Run() }\n", "package a\nfunc main() { y := 1 }\n", "package a\ntype T struct{}\n", "package a\nvar v = 1\n", "package a\nfunc init() { x.Run(1) }\nfunc other() { x.Run() }\n"],
  python: ["", "# comment\n", "from a import b\n", "import os\n__all__ = [\"a\"]\n", "def f():\n  pass\n", "class A:\n  pass\n", "x = 1\n", "from . import a\nimport b\n"],
  dotnet: ["", "using System;\n", "namespace A;\n", "using System;\nnamespace A;\npublic class C {}\n", "global using System;\n", "int x = 1;\n"],
  "c-cpp": ["", "#include <a.h>\n", "#pragma once\n", "#define F(x) x\n", "struct A { int x; };\n", "int f() { return 1; }\n", "using A = int;\n", "int x;\n"],
  tex: ["", "% comment\n", "\\NeedsTeXFormat{LaTeX2e}\\ProvidesPackage{semio-graph}\\input{a/b/📐️.tex}\n", "\\NeedsTeXFormat{LaTeX2e}\\ProvidesPackage{semio-graph}[2024/01/01 Graph]\\input{../a/📐️.tex}\\endinput\n", "\\NeedsTeXFormat{LaTeX2e}\\ProvidesPackage{x}\\input{a/b.tex}\n", "\\newcommand{\\a}{b}\n", "\\RequirePackage{x}\n", "\\input{a}\n"],
  css: ["", "/* c */\n", "@import \"a.css\";\n", "@import url(b.css);\n@source \"../x\";\n", "a { color: red; }\n", "color: red;\n", "@media x;\n", "/* unclosed\n", "@import \"a\" screen;\n@charset \"utf-8\";\n"],
};
const validators = { typescript: ["package-glue", "command-router", "vitest-configuration", "tool-config-vitest", "eslint-configuration", "tool-config-tailwind", "tool-config-postcss", "tool-config-eslint", "tool-config-dependency-cruiser"], javascript: ["package-glue", "command-router", "eslint-configuration", "tool-config-tailwind"], python: ["package-glue", "pytest-configuration"], rust: ["package-glue"], go: ["package-glue"], dotnet: ["package-glue"], "c-cpp": ["package-glue"], tex: ["package-glue"], css: ["package-glue"] };
const vitest = ["import { defineConfig } from \"vitest/config\";\nexport default defineConfig({ test: { include: [\"a\"] } });\n", "import { defineConfig } from \"vitest/config\";\nconst base = { a: 1 };\nexport default defineConfig(base);\n", "import { defineConfig } from \"vitest/config\";\nconst unused = 1;\nexport default defineConfig({});\n", "import { defineConfig } from \"vitest/config\";\nconst plugins = [];\nif (process.env.X) { plugins.push(a()); }\nexport default defineConfig({ plugins });\n", "import { defineConfig } from \"vitest/config\";\nexport default defineConfig({});\nexport default defineConfig({});\n", "import { defineConfig } from \"vite\";\nexport default defineConfig({});\n"];
const tools = ["export default { content: [\"a\"], theme: {}, plugins: [] };\n", "export default { eslint: true };\n", "export default { forbidden: [], options: {} };\n", "export default { postcss: 1 };\n", "export const a = 1;\nexport default {};\n", "import a from \"a\";\nexport default a;\n"];
const pytest = ["[tool.pytest]\n", "import pytest\n", "import pytest\ndef f(): pass\n", "pytest\n"];
const cases = [];
for (const [analyzer, grammar] of Object.entries(grammars)) {
  const contents = [...(synthetic[analyzer] ?? []), ...pick(analyzer, 45)];
  if (analyzer === "typescript") contents.push(...vitest, ...tools);
  if (analyzer === "javascript") contents.push(...tools);
  if (analyzer === "python") contents.push(...pytest);
  for (const content of contents) {
    const decision = classifyPackageSource(content, grammar);
    const dispositions = {};
    for (const validator of validators[analyzer] ?? ["package-glue"]) dispositions[validator] = classifyPackageSourceDisposition(content, { contractKind: "fixed", disposition: "adapter-source", validator, grammarId: analyzer, authority: "", verification: "" }, grammar);
    cases.push({ analyzer, grammar, content, role: decision.role, evidence: decision.evidence, dispositions });
  }
}
writeFileSync(out, JSON.stringify({ grammars, cases }, null, 1) + "\n");
const counts = {};
for (const row of cases) counts[row.analyzer + ":" + row.role] = (counts[row.analyzer + ":" + row.role] ?? 0) + 1;
console.error(cases.length, JSON.stringify(counts));
console.error(Math.round(JSON.stringify(cases).length / 1024) + " KiB");
