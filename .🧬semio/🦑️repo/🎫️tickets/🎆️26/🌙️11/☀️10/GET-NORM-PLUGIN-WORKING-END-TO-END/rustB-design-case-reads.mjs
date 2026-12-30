// 🔎️ Lists per design case what its evaluator reads that the entry does not offer, every fallback value and every catch-all match arm on the way, following helpers that take the case.
// usage, from the repository root: node rustB-design-case-reads.mjs <norm> ; a planted case must be found or nothing is printed (exit 3).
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
    if (/tests|oracles|📦️packages|✏️editor|🎬️scene|🖐️handcrafted|🚪️io|target/u.test(entry.name)) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.name.endsWith(".rs")) files.push([path.split("✳️any/")[1] ?? path, readFileSync(path, "utf8")]);
  }
})(root);
const PLANT = `
fn zz_helper(c: &Case) -> f64 { let k = c.o("zz_hidden", 1.0); let q = c.values.numbers.get("zz_direct").copied().unwrap_or(2.0); match c.so("zz_class", "a") { "a" => k, _ => q } }
fn zz_eval(c: &Case) -> R { c.n("zz_missing")?; zz_helper(c) }
const ZZ: Entry = Entry { id: "ZZ-99", part: "p", inputs: &["zz_class"], eval: zz_eval };
`;
files.push(["planted.rs", PLANT]);

/** 🔬️ One pass over the sources: the report lines, and the evaluator of the first entry. */
function analyse(files) {
const fns = new Map();
const entries = [];
const consts = new Map();
let first;
const literal = (node) => node?.type === "string_literal" && node.text.slice(1, -1);
for (const [file, text] of files) {
  const tree = parser.parse((index) => text.slice(index, index + 16384));
  const visit = (node) => {
    if (node.type === "mod_item" && /cfg\(test/.test(node.previousNamedSibling?.text ?? "")) return;
    if (node.type === "const_item" || node.type === "static_item") consts.set(node.childForFieldName("name").text, node.childForFieldName("value"));
    if (node.type === "function_item") {
      const name = node.childForFieldName("name").text;
      const params = node.childForFieldName("parameters").namedChildren;
      let owner = node.parent;
      while (owner && owner.type !== "impl_item") owner = owner.parent;
      const method = params.some((p) => p.type === "self_parameter") && /^(Case|Inputs|DesignCase|CaseRow)/.test(owner?.childForFieldName("type")?.text ?? "");
      const vars = params.filter((p) => p.type === "parameter" && /\b(Case|Inputs|DesignCase|CaseRow)\b/.test(p.childForFieldName("type").text)).map((p) => p.childForFieldName("pattern").text);
      if (method) vars.push("self");
      if (vars.length) (fns.get(name) ?? fns.set(name, []).get(name)).push({ file, node, vars, method });
    }
    if (node.type === "struct_expression" && /(^|::)(Case)?Entry$/.test(node.childForFieldName("name").text)) {
      const fields = Object.fromEntries(node.childForFieldName("body").namedChildren.filter((c) => c.type === "field_initializer").map((c) => [c.childForFieldName("field")?.text ?? c.namedChildren[0].text, c.childForFieldName("value") ?? c.namedChildren.at(-1)]));
      if (fields.id && fields.eval) entries.push({ file, id: literal(fields.id) || fields.id.text, inputs: fields.inputs, eval: fields.eval });
    }
    if (node.type === "call_expression" && /(^|::)(entry_of|entry)$/.test(node.childForFieldName("function").text)) {
      const args = node.childForFieldName("arguments").namedChildren.filter((c) => !c.type.includes("comment"));
      if (args.length >= 7 && literal(args[0])) entries.push({ file, id: literal(args[0]), inputs: args[5], eval: args.at(-1) });
    }
    node.namedChildren.forEach(visit);
  };
  visit(tree.rootNode);
}

/** 🩸️ Everything one body reads from the case, including through the helpers it hands the case to. */
function reads(body, vars, file, seen) {
  const out = { keys: new Set(), defaults: new Map(), arms: new Map() };
  const merge = (more) => {
    more.keys.forEach((k) => out.keys.add(k));
    for (const part of ["defaults", "arms"]) for (const [k, v] of more[part]) out[part].set(k, v);
  };
  const at = (node) => `${file.split("/").at(-2) ?? file}:${node.startPosition.row + 1}`;
  const flat = (node) => node.text.replace(/\s+/g, " ").slice(0, 110);
  const follow = (name, method) => {
    for (const fn of fns.get(name) ?? []) {
      if (fn.method !== method || seen.has(fn)) continue;
      seen.add(fn);
      merge(reads(fn.node.childForFieldName("body"), fn.vars, fn.file, seen));
    }
  };
  const ofCase = (node) => node && (vars.includes(node.text) || vars.some((v) => node.text.startsWith(`${v}.`) && !node.text.includes("(")));
  const visit = (node) => {
    if (node.type === "call_expression") {
      let callee = node.childForFieldName("function");
      if (callee.type === "generic_function") callee = callee.childForFieldName("function");
      const args = node.childForFieldName("arguments").namedChildren.filter((c) => !c.type.includes("comment"));
      if (callee.type === "field_expression" && ofCase(callee.childForFieldName("value"))) {
        const name = callee.childForFieldName("field").text;
        const key = literal(args[0]) || (/^[A-Z_]+(\[\d+\])?$/.test(args[0]?.text ?? "") ? args[0].text : undefined);
        if (key) {
          out.keys.add(key);
          let chain = node;
          while (chain.parent?.type === "field_expression" && chain.parent.parent?.type === "call_expression") {
            const next = chain.parent.childForFieldName("field").text;
            if (/^(unwrap_or|unwrap_or_else|unwrap_or_default|map_or|map_or_else|is_ok_and|is_some_and)$/.test(next)) out.defaults.set(`${key}@${at(node)}`, flat(chain.parent.parent));
            chain = chain.parent.parent;
          }
          if (args.length > 1) out.defaults.set(`${key}@${at(node)}`, flat(args[1]));
          if (/^(flag|is_set|yes)$/.test(name)) out.defaults.set(`${key}@${at(node)}`, `${name}()`);
        } else follow(name, true);
      } else if (callee.type === "identifier" || callee.type === "scoped_identifier") {
        if (args.some((a) => ofCase(a.type === "reference_expression" ? a.childForFieldName("value") : a))) follow(callee.text.split("::").at(-1), false);
      } else if (callee.type === "field_expression" && /\.(numbers|texts|lists)$/.test(callee.childForFieldName("value").text) && literal(args[0])) {
        const key = literal(args[0]);
        out.keys.add(key);
        let chain = node;
        while (chain.parent?.type === "field_expression" && chain.parent.parent?.type === "call_expression") {
          if (/^(unwrap_or\w*|map_or\w*|is_some_and)$/.test(chain.parent.childForFieldName("field").text)) out.defaults.set(`${key}@${at(node)}`, flat(chain.parent.parent));
          chain = chain.parent.parent;
        }
      }
    }
    if (node.type === "match_arm") {
      const pattern = node.childForFieldName("pattern").text;
      const value = node.childForFieldName("value");
      if (/^(_|other|[a-z]\w*)$/.test(pattern) && !/^(return )?Err\(|return Err|panic!|unreachable!|^None$/.test(value.text)) out.arms.set(at(node), `${flat(node.parent.parent.childForFieldName("value") ?? node)} => ${flat(node)}`);
    }
    node.namedChildren.forEach(visit);
  };
  visit(body);
  return out;
}

const offeredOf = (node) => {
  let value = node;
  for (let hops = 0; value && hops < 3; hops++) {
    if (value.type === "identifier") value = consts.get(value.text);
    else if (value.type === "reference_expression") value = value.childForFieldName("value");
    else break;
  }
  return value?.type === "array_expression" ? value.namedChildren.map(literal).filter(Boolean) : undefined;
};
const lines = [];
let lost = 0;
for (const entry of entries) {
  const offered = offeredOf(entry.inputs);
  let found;
  if (entry.eval.type === "closure_expression") found = reads(entry.eval, entry.eval.childForFieldName("parameters").namedChildren.map((p) => p.text.split(":")[0]), entry.file, new Set());
  else {
    const name = entry.eval.text.split("::").at(-1);
    const all = fns.get(name) ?? [];
    const own = all.filter((fn) => fn.file === entry.file);
    const chosen = own.length ? own : all;
    if (!chosen.length) lost++, lines.push(`${entry.id}: evaluator ${entry.eval.text} not found`);
    if (chosen.length && entry.file !== "planted.rs") first ??= { id: entry.id, fn: chosen[0] };
    const seen = new Set(chosen);
    found = chosen.map((fn) => reads(fn.node.childForFieldName("body"), fn.vars, fn.file, seen)).reduce((a, b) => ({ keys: new Set([...a.keys, ...b.keys]), defaults: new Map([...a.defaults, ...b.defaults]), arms: new Map([...a.arms, ...b.arms]) }), { keys: new Set(), defaults: new Map(), arms: new Map() });
  }
  if (!offered) lines.push(`${entry.id}: inputs not readable (${entry.inputs?.text.slice(0, 60)})`);
  const hidden = [...found.keys].filter((key) => !offered?.includes(key));
  for (const key of hidden) lines.push(`${entry.id}\thidden\t${key}`);
  for (const [where, text] of found.defaults) lines.push(`${entry.id}\tdefault\t${where.split("@")[0]}${offered?.includes(where.split("@")[0]) ? "" : " (not offered)"}\t${text}\t${where.split("@")[1]}`);
  for (const [where, text] of found.arms) lines.push(`${entry.id}\tarm\t${where}\t${text}`);
}
return { lines, entries, lost, first };
}
const { lines, entries, lost, first } = analyse(files);
const { node, file, vars } = first.fn;
const open = node.childForFieldName("body").startIndex + 1;
const real = files.map(([name, text]) => (name === file ? [name, `${text.slice(0, open)} let _ = ${vars[0]}.o("zz_real", 1.0);${text.slice(open)}`] : [name, text]));
if (!analyse(real).lines.includes(`${first.id}\thidden\tzz_real`)) {
  console.error(`a read planted in the evaluator of ${first.id} was not found`);
  process.exit(3);
}
const planted = lines.filter((line) => line.startsWith("ZZ-99"));
const wanted = [/hidden\tzz_hidden/, /hidden\tzz_direct/, /hidden\tzz_missing/, /default\tzz_hidden/, /default\tzz_direct/, /default\tzz_class/, /arm\t/];
const missed = wanted.filter((pattern) => !planted.some((line) => pattern.test(line)));
if (missed.length) {
  console.error(`planted case not found: ${missed.join(" ")}`);
  process.exit(3);
}
for (const line of lines) if (!line.startsWith("ZZ-99")) console.log(line);
console.error(`${norm}: ${entries.length - 1} entries, ${lost} evaluators not found, planted case and planted read in ${first.id} found`);
