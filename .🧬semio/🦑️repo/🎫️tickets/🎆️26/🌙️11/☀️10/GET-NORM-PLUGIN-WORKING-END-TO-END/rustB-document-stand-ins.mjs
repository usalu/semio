// 🔎️ Lists where a document check of one norm goes on with another value when a document field is empty: if/else on emptiness, unwrap_or, floors, and case inputs set only when filled whose evaluator then has a default.
// usage, from the repository root: node rustB-document-stand-ins.mjs <norm> ; planted stand-ins must be found or nothing is printed (exit 3).
import { readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const require = createRequire(resolve("package.json"));
const Parser = require("web-tree-sitter");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const norm = process.argv[2];
const artifacts = "✏️s/🔌️plugins/📕️norm/🗿️artifacts";
const root = join(artifacts, readdirSync(artifacts).find((name) => name.endsWith(norm)));
const files = [];
(function walk(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (/tests|oracles|✏️editor|🎬️scene|🖐️handcrafted|🚪️io|📦️packages|🧬️mutations|🔺️diff|📸️snapshot|📚️inputs|🗂️cases|^target$|node_modules|🗑️/u.test(entry.name)) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.name.endsWith(".rs")) files.push([path.split("✳️any/")[1] ?? path, readFileSync(path, "utf8")]);
  }
})(root);
const fieldNames = new Set();
(function fields(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      if (!/tests|target|node_modules|🗑️/u.test(entry.name)) fields(path);
    } else if (entry.name.endsWith(".rs") && path.includes("📸️snapshot")) for (const m of readFileSync(path, "utf8").matchAll(/^\s*pub ([a-z_0-9]+):/gm)) fieldNames.add(m[1]);
  }
})(root);

/** 🔬️ The candidate lines of a set of sources. */
function analyse(files, fields) {
  const lines = [];
  const conditional = new Map();
  const defaults = [];
  const flat = (node, size = 200) => node.text.replace(/\s+/g, " ").slice(0, size);
  const fieldOf = (text) => [...text.matchAll(/\.([a-z_0-9]+)\b(?!\s*\()/g)].map((m) => m[1]).filter((n) => fields.has(n));
  for (const [file, text] of files) {
    const tree = parser.parse((index) => text.slice(index, index + 16384));
    const at = (node) => `${file.split("/").slice(-2).join("/")}:${node.startPosition.row + 1}`;
    const visit = (node, scope) => {
      if (node.type === "mod_item" && /cfg\(test/.test(node.previousNamedSibling?.text ?? "")) return;
      if (node.type === "function_item") scope = node.childForFieldName("name").text;
      if (node.type === "if_expression") {
        const condition = node.childForFieldName("condition").text.replace(/\s+/g, " ");
        const alternative = node.childForFieldName("alternative");
        const names = fieldOf(condition);
        const emptiness = /(>|>=|==|!=|<=)\s*0(\.0)?\b|is_empty\(\)|is_some|is_none|> *0\b|is_finite/.test(condition);
        if (names.length && emptiness) {
          const consequence = node.childForFieldName("consequence").text;
          const setter = [...consequence.matchAll(/with_(?:n|s|v|text|number|vec)\(\s*"([a-z_0-9]+)"/g)].map((m) => m[1]);
          for (const key of setter) conditional.set(key, `${at(node)} if ${condition.slice(0, 90)}`);
          if (alternative && !/Err\(|refused|invalid|missing|Unverified|NotApplicable|not_applicable|gap\(|push\(/.test(alternative.text) && node.text.length < 420) lines.push(`ifelse\t${at(node)}\t${scope}\t${flat(node, 260)}`);
        }
      }
      if (node.type === "call_expression") {
        const callee = node.childForFieldName("function");
        const args = node.childForFieldName("arguments");
        if (callee.type === "field_expression") {
          const method = callee.childForFieldName("field").text;
          const receiver = callee.childForFieldName("value").text.replace(/\s+/g, " ");
          if (/^(unwrap_or|unwrap_or_else|unwrap_or_default|map_or|map_or_else)$/.test(method) && fieldOf(node.text).length) lines.push(`unwrap\t${at(node)}\t${scope}\t${flat(node)}`);
          if (/^(max)$/.test(method) && fieldOf(receiver).length && /^\(\s*(\d*\.?\d+(e-?\d+)?)\s*\)$/.test(args.text) && !/^\(\s*0(\.0)?\s*\)$/.test(args.text)) {
            const floor = Number.parseFloat(args.text.slice(1));
            if (floor > 1e-5) lines.push(`floor\t${at(node)}\t${scope}\t${flat(node.parent, 160)}`);
          }
          const key = args.namedChildren[0]?.type === "string_literal" && args.namedChildren[0].text.slice(1, -1);
          if (/^(o|so|flag)$/.test(method) && key && args.namedChildren.length === 2 && !/^0(\.0)?$|^""$/.test(args.namedChildren[1].text)) defaults.push({ key, at: at(node), scope, value: args.namedChildren[1].text });
        }
      }
      node.namedChildren.forEach((child) => visit(child, scope));
    };
    visit(tree.rootNode, "");
  }
  for (const d of defaults) if (conditional.has(d.key)) lines.push(`joined\t${d.at}\t${d.scope}\t"${d.key}" default ${d.value} <- set only ${conditional.get(d.key)}`);
  return lines;
}

const PLANT = `
fn zz_build(d: &D) -> Case { let mut c = Case::new(); if d.zz_beta > 0.0 { c = c.with_n("zz_beta", d.zz_beta); } let g = if d.zz_gamma > 0.0 { d.zz_gamma } else { 19.0 }; let h = d.zz_list.first().map_or(2.0, |x| x.h); let w = d.zz_width.max(1.0); c }
fn zz_eval(c: &Case) -> R { let beta = c.o("zz_beta", 0.25); }
`;
const planted = analyse([["zz/planted.rs", PLANT]], new Set(["zz_beta", "zz_gamma", "zz_list", "zz_width"])).join("\n");
const missed = [/ifelse.*zz_gamma/, /unwrap.*zz_list/, /floor.*zz_width/, /joined.*zz_beta.*0\.25/].filter((pattern) => !pattern.test(planted));
if (missed.length) {
  console.error(`planted stand-in not found: ${missed.join(" ")}\n${planted}`);
  process.exit(3);
}
const lines = analyse(files, fieldNames);
for (const line of lines) console.log(line);
console.error(`${norm}: ${files.length} files, ${fieldNames.size} document fields, ${["ifelse", "unwrap", "floor", "joined"].map((k) => `${lines.filter((l) => l.startsWith(k)).length} ${k}`).join(", ")}`);
