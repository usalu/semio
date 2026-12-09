import { readFileSync, writeFileSync, readdirSync } from "node:fs";
const R = "/Users/ueli/Documents/semio/";
const L = R + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const D = L + "🔍️discovery/";
const { ecmaTokens } = await import(R + "🧰️framework/🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🟦️.ts");
const out = D + "🔡️js-regex/🧫️fixtures/🔣️.json";
const cut = (text, n) => Array.from(text).slice(0, n).join("");
const read = (p, n = 4000) => cut(readFileSync(p, "utf8"), n);

const literalFiles = ["🏷️package-source-classification", "🎯️taxonomy-path-matching", "🔭️repository-scan", "📂️semantic-directory-kinds", "🪧️owner-markers", "🛣️ecma-command-routes", "🧱️package-implementation-admission", "🧩️semantic-census", "🔐️taxonomy-authority"].map((d) => D + d + "/🟦️.ts");
const literals = new Map();
for (const file of literalFiles) {
  for (const token of ecmaTokens(readFileSync(file, "utf8"))) {
    if (token.kind !== "regex") continue;
    const cut = token.text.lastIndexOf("/");
    const key = token.text.slice(1, cut) + "\0" + token.text.slice(cut + 1).replace(/[gy]/g, "");
    literals.set(key, [token.text.slice(1, cut), token.text.slice(cut + 1).replace(/[gy]/g, "")]);
  }
}

const hand = [
  ["abc", ""], ["a|b|c", ""], ["a|", ""], ["(a)(b)?", ""], ["(?:ab)+", ""], ["a*", ""], ["a+?", ""], ["a{2}", ""], ["a{2,}", ""], ["a{1,3}?", ""], ["a{,3}", ""], ["(a*)*", ""], ["(a*)+", ""], ["(a|ab)(c|bcd)(d*)", ""],
  ["^a", ""], ["a$", ""], ["^a", "m"], ["a$", "m"], ["^$", "m"], [".", ""], [".", "s"], [".+", "s"], ["\\d+", ""], ["\\D+", ""], ["\\w+", ""], ["\\W+", ""], ["\\s+", ""], ["\\S+", ""], ["\\bfoo\\b", ""], ["\\Bo", ""],
  ["[abc]+", ""], ["[^abc]+", ""], ["[a-c-e]+", ""], ["[\\d-x]", ""], ["[\\w.]+", ""], ["[\\s\\S]*?x", ""], ["[^]", ""], ["[]", ""], ["[\\]]", ""], ["[\\b]", ""], ["[\\u{1F600}-\\u{1F64F}]", "u"], ["\\u{1F600}", "u"], ["\\uD83D\\uDE00", "u"], ["\\x41\\u0042\\cJ", ""],
  ["\\n\\r\\t\\v\\f\\0", ""], ["\\/\\.\\*\\+", ""], ["(?=a)a", ""], ["(?!a)\\w", ""], ["(?<=a)b", ""], ["(?<!a)b", ""], ["(?<=(\\d+)(\\d+))$", ""], ["(?<=\\1(a))b", ""], ["(a)\\1", ""], ["(?<n>a)\\k<n>", ""], ["(?<y>\\d{4})-(?<m>\\d{2})", ""],
  ["(z)((a+)?(b+)?(c))*", ""], ["(a*)*b", ""], ["(?:a?)*?b", ""], ["(?=(a+))a*b\\1", ""], ["(.*?)a(?!(a+)b\\2c)\\2(.*)", ""],
  ["abc", "i"], ["[a-z]+", "i"], ["\\u00e9", "i"], ["ÄÖ", "i"], ["straße", "i"], ["(a)\\1", "i"], ["\\p{L}+", "u"], ["\\P{L}+", "u"], ["\\p{N}+", "u"], ["\\p{Nd}+", "u"], ["\\p{M}", "u"], ["\\p{Lu}\\p{Ll}", "u"],
  ["\\p{Extended_Pictographic}", "u"], ["\\p{Emoji_Presentation}", "u"], ["\\p{Regional_Indicator}{2}", "u"], ["[$_\\p{ID_Start}]", "u"], ["[$_\\u200c\\u200d\\p{ID_Continue}]+", "u"], ["^\\p{Extended_Pictographic}$", "u"],
  ["[\\p{L}\\p{N}\\p{M}\\p{Extended_Pictographic}\\p{Regional_Indicator}\\u200d._-]+", "u"], ["\\p{Emoji}", "u"],
  ["a**", ""], ["(", ""], [")", ""], ["[a", ""], ["a{2,1}", ""], ["\\", ""], ["(?<n>a)(?<n>b)", ""], ["\\p{Bogus}", "u"], ["\\k<x>", "u"], ["a{", "u"], ["a{", ""], ["\\q", "u"], ["\\q", ""], ["]", "u"], ["]", ""], ["}", ""], ["{", ""], ["^*", ""], ["(?=a)*", ""], ["(?=a)*", "u"], ["\\1(a)", ""], ["\\2(a)", "u"], ["x{2,3}?y", ""], ["(?:)", ""], ["()", ""], ["a|b|", ""],
  ["(?:a|b)*c", ""], ["[^;]+;", ""], ["(?:\\s*(?:\\/\\/.*|\\/\\*[\\s\\S]*?\\*\\/))*", ""], ["^(?:\\s*(?:from\\s+\\S+\\s+import\\s+[^\\n]+|import\\s+[^\\n]+)\\s*)+$", ""], ["(?:a+)+b", ""], ["(\\w+)\\s\\1", ""], ["(?:(a)|b)+", ""], ["(?:(a)|(b))+", ""], ["(a)|b", ""],
];
const shortInputs = ["", "a", "abc", "aaa", "ab", "abcd", "aab", "foo bar foo", "a b  c\t\nd", "1234-56-78", "xyz", "ABC aBc", "éÉ straße STRASSE", "😀 a 😀😀", "🇨🇭🇩🇪 x", "✏️s/🔌️plugins", "a\nb\r\nc\u2028d", "aaaaab", "zaacbbbcac", "aba", "abab", "z_$a1 ✒️ö", "\u0301a\u0301", "foo;bar;", "from x import y\nimport z\n", "// c\n/* d */ e"];
const globs = ["**/📜️script.ts", "a/*/b?", "x[a-c]y", "**", "*.ts", "a/**/b", "🧰️framework/**/📦️packages/🦀️rust/Cargo.toml", "?x", "a.b+c(d)", "[!a]", "[^a]b", "**/*.rs", "a/**"];
const globPaths = ["a/b/📜️script.ts", "📜️script.ts", "a/x/bq", "xby", "a.ts", "a/b/c/b", "a/b", "b", "x/y/z.rs", "a.b+c(d)", "🧰️framework/x/y/📦️packages/🦀️rust/Cargo.toml", "ab", "a/", "a/b/c"];
function globExpression(pattern) {
  let expression = "^";
  for (let index = 0; index < pattern.length;) {
    if (pattern.slice(index, index + 3) === "**/") { expression += "(?:[^/]+/)*"; index += 3; continue; }
    const character = pattern[index];
    if (character === "*" && pattern[index + 1] === "*") { expression += ".*"; index += 2; continue; }
    if (character === "*") expression += "[^/]*";
    else if (character === "?") expression += "[^/]";
    else if (character === "[") { const end = pattern.indexOf("]", index + 1); if (end < 0) { expression += "\\["; index += 1; continue; } expression += pattern.slice(index, end + 1); index = end; }
    else expression += character.replace(/[\\^$.*+?()[\]{}|]/gu, "\\$&");
    index += 1;
  }
  return `${expression}$`;
}

const taxonomy = JSON.parse(readFileSync(L + "🔣️taxonomy.json", "utf8"));
const slugs = new Set();
(function walk(value) { if (value && typeof value === "object") for (const [key, child] of Object.entries(value)) { if ((key === "slugPattern" || key === "memberSlugPattern" || key === "sourceFilenamePattern") && typeof child === "string") slugs.add(child); else walk(child); } })(taxonomy);
const slugInputs = ["", "a-b", "A", "a_b", "1.2.3", "😀", "ab12", "lib.ts"];

const scriptHome = D;
const bigInputs = [
  read(D + "🏷️package-source-classification/🟦️.ts", 6000),
  read(D + "🔭️repository-scan/🟦️.ts", 6000),
  read(D + "🧩️semantic-census/🦀️.rs", 3000),
  read(D + "🔭️repository-scan/🦀️.rs", 3500),
  read(D + "🧩️semantic-census/🧮️scanners/🦀️.rs", 3500),
  read(R + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️authoring/🟦️.ts", 3000),
  read(R + "🧰️framework/📦️packages/🟦️typescript/🧪️tests/🔌️sdk-surface/🟦️.ts", 2500),
  '[package]\nname = "x"\n\n[package.metadata.semio]\nrole = "library"\nid = "x-lib"\n\n[dependencies]\nfoo = "1"\n',
  '@import "./a.css";\n@import url("b.css");\n@source "../c";\n.rule { color: red; }\n/* c */\n',
  "\\NeedsTeXFormat{LaTeX2e}\n\\ProvidesPackage{semio-graph}[2024/01/01 x]\n\\input{../📐️.tex}\n\\endinput\n",
  "package main\n\nimport (\n\t\"fmt\"\n)\n\nfunc main() {\n\tfmt.Println(\"x\")\n}\n",
  "from .a import b\nimport os\n__all__ = ['a']\n\ndef f():\n    return 1\n",
  "#include <x.h>\n#define F(a) (a)\nint main() { return 0; }\n",
  "using System;\nnamespace A.B;\npublic class C { public void M() {} }\n",
  "import { a } from \"./a.ts\";\nexport * from \"./b.ts\";\nexport { c } from './c';\nexport default function f() { return g(); }\nexport const x = (y) => { return z(y); };\nregisterThing(a);\n",
  "pub mod a;\n#[path = \"b/🦀️.rs\"]\npub mod b;\nuse c::d;\nsemio_plugin::plugin_exports!(A, B::C);\ninventory::submit!(X::new(&Y));\nfn main() { run() }\n",
  "mod m { pub use a::b; }\n#![allow(x)]\n#[cfg(test)] #[path = \"t.rs\"] mod tests;\n",
  "line1\nline2\r\nline3\u2028line4 😀 ✏️ 🇨🇭\n  x = 1\n",
  "/* unterminated \"string 'x' `y` // z",
  "export interface A { x: number }\nexport type T = string;\nclass K {}\n",
];
const unbalanced = cut(bigInputs[2].replace(/\}/g, ""), 1500);
bigInputs.push(unbalanced);

const cases = [];
const LIMIT = 30;
const inputs = [];
function run(pattern, flags, input) {
  const row = { pattern, flags };
  if (input.length > 80) { let at = inputs.indexOf(input); if (at < 0) at = inputs.push(input) - 1; row.inputIndex = at; } else row.input = input;
  let re;
  try { re = new RegExp(pattern, flags + "g"); } catch { row.error = true; return row; }
  const all = [...input.matchAll(re)];
  row.matchCount = all.length;
  row.matches = all.slice(0, LIMIT).map((m) => ({ text: m[0], index: m.index, groups: m.slice(1).map((g) => g ?? null) }));
  if (input.length <= 80) row.split = input.split(new RegExp(pattern, flags));
  return row;
}
const add = (pattern, flags, input) => { const row = run(pattern, flags, input); if (JSON.stringify(row).replace(/\\ud[89ab][0-9a-f]{2}\\ud[c-f][0-9a-f]{2}/gi, "").match(/\\ud[89a-f][0-9a-f]{2}/i)) return; cases.push(row); };
for (const [pattern, flags] of hand) for (const input of shortInputs) add(pattern, flags, input);
for (const [pattern, flags] of literals.values()) { for (const input of shortInputs) add(pattern, flags, input); for (const input of bigInputs) add(pattern, flags, input); }
for (const glob of globs) { const expression = globExpression(glob); for (const path of globPaths) add(expression, "u", path); }
for (const pattern of slugs) for (const input of slugInputs) add("^(?:" + pattern + ")$", "u", input);
const sets = ["export function a() {}", "  x ", "😀"];
writeFileSync(out, JSON.stringify({ limit: LIMIT, inputs, cases }));
console.log("cases", cases.length, "literals", literals.size, "slugs", slugs.size, "bytes", JSON.stringify(cases).length);
