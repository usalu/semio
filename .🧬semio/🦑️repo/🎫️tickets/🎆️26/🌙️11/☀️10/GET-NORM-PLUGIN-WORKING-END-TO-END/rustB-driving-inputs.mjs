import { createRequire } from "node:module";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = "/Users/ueli/Documents/semio";
const NORM = join(ROOT, "✏️s/🔌️plugins/📕️norm");
const TICKET = fileURLToPath(new URL(".", import.meta.url));
const require = createRequire(join(ROOT, "package.json"));
const Parser = require("web-tree-sitter");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));

/** 🗂️ Non-test Rust sources and input tables below a folder. */
function walk(folder, out = []) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      if (!/^(target|node_modules)$|🧪️tests|🔮️oracles|📦️packages/u.test(entry.name)) walk(path, out);
    } else if ((entry.name.endsWith(".rs") && !/tests?\.rs$/u.test(entry.name)) || path.endsWith("📚️inputs/🔣️.json")) out.push(path);
  }
  return out;
}

/** 🌳️ Functions of one source outside `cfg(test)` modules. */
function functions(file, node, out) {
  if (node.type === "mod_item" && node.previousNamedSibling?.text.includes("cfg(test)")) return out;
  if (node.type === "function_item") {
    const params = node.childForFieldName("parameters")?.namedChildren.filter((p) => p.type === "parameter").map((p) => names(p.childForFieldName("pattern"))) ?? [];
    out.push({ file, name: node.childForFieldName("name").text, params, body: node.childForFieldName("body") });
  }
  for (const child of node.namedChildren) functions(file, child, out);
  return out;
}

/** 🔤️ Identifiers a pattern binds. */
function names(pattern, out = []) {
  if (!pattern) return out;
  if (pattern.type === "identifier" || pattern.type === "shorthand_field_identifier") out.push(pattern.text);
  for (const child of pattern.namedChildren) names(child, out);
  return out;
}

const shared = ["⚖️compliance", "🧮️mechanics", "🎬️structural-scene"].flatMap((folder) => walk(join(NORM, folder)));
const parse = (files) => files.filter((f) => f.endsWith(".rs")).flatMap((file) => functions(file, parser.parse(readFileSync(file, "utf8")).rootNode, []));
const sharedFunctions = parse(shared);
const sections = [];
for (const norm of readdirSync(join(NORM, "🗿️artifacts")).sort()) {
  const files = walk(join(NORM, "🗿️artifacts", norm));
  const inputs = new Map();
  for (const table of files.filter((f) => f.endsWith(".json")))
    for (const row of JSON.parse(readFileSync(table, "utf8")).inputs)
      if (["number", "vector", "series"].includes(row.kind)) inputs.set(row.key, { ranged: (inputs.get(row.key)?.ranged ?? true) && ("min" in row || "max" in row), scopes: [...(inputs.get(row.key)?.scopes ?? []), ...(row.scope ? [row.scope] : [])] });
  const own = parse(files);
  for (const file of files.filter((f) => f.endsWith(".rs")))
    for (const found of readFileSync(file, "utf8").matchAll(/InputSpec::(?:number|vector|series)\(\s*"([^"]+)"([^\n]*)/gu))
      if (!inputs.has(found[1])) inputs.set(found[1], { ranged: found[2].includes(".range("), scopes: [] });
  const open = new Set([...inputs].filter(([, row]) => !row.ranged).map(([key]) => key));
  if (!inputs.size) continue;
  const hits = trace([...own, ...sharedFunctions], open);
  sections.push({ norm, total: inputs.size, open: open.size, hits });
}

/** 🩸️ Follows the values of the given keys through bindings, fields, calls and returns until nothing changes, and returns the sinks they reach. */
function trace(all, keys) {
  const byName = new Map();
  for (const fn of all) byName.set(fn.name, [...(byName.get(fn.name) ?? []), fn]);
  const fields = new Map(), locals = new Map(all.map((fn) => [fn, new Map()])), returns = new Map(), sinks = new Map();
  let changed = true;
  const add = (map, name, labels) => {
    const known = map.get(name) ?? new Map();
    for (const [label, via] of labels) if (!known.has(label)) (known.set(label, via), (changed = true));
    if (known.size) map.set(name, known);
  };
  const merge = (...maps) => new Map(maps.flatMap((m) => [...m]));
  const none = new Map();
  for (let round = 0; changed && round < 8; round++) {
    changed = false;
    for (const fn of all) {
      if (!fn.body) continue;
      const scope = locals.get(fn);
      const where = (node) => `${relative(NORM, fn.file)}:${node.startPosition.row + 1}`;
      const sink = (node, kind, labels) => {
        for (const [label] of labels) sinks.set(`${label}\t${where(node)}\t${kind}`, node.text.split("\n")[0].trim().slice(0, 110));
      };
      const visit = (node) => {
        if (!node) return none;
        const type = node.type;
        if (type === "string_literal") return keys.has(node.text.slice(1, -1)) && node.parent?.type === "arguments" ? new Map([[node.text.slice(1, -1), where(node)]]) : none;
        if (type === "identifier" || type === "shorthand_field_identifier") return scope.get(node.text) ?? none;
        if (type === "field_expression") {
          const base = visit(node.childForFieldName("value"));
          return merge(base, fields.get(node.childForFieldName("field").text) ?? none);
        }
        if (type === "call_expression") {
          let callee = node.childForFieldName("function");
          if (callee.type === "generic_function") callee = callee.childForFieldName("function");
          const args = node.childForFieldName("arguments").namedChildren.map(visit);
          const method = callee.type === "field_expression";
          const name = method ? callee.childForFieldName("field").text : callee.text.split("::").pop();
          const receiver = method ? visit(callee.childForFieldName("value")) : none;
          const bound = node.childForFieldName("arguments").namedChildren;
          if ((name === "min" || name === "clamp") && method && bound.every((a) => /^[-0-9_.]+(f64|u32|usize)?$|^[A-Z0-9_:]+$/u.test(a.text))) return none;
          if (name === "with_capacity" || name === "reserve") sink(node, "allocation", args[0] ?? none);
          if (name === "step_by") sink(node, "loop", args[0] ?? none);
          const targets = (byName.get(name) ?? []).filter((t) => (method ? true : !/^[A-Z]/u.test(callee.text) ));
          const local = targets.filter((t) => t.file === fn.file);
          const chosen = local.length ? local : targets.length <= 3 ? targets : [];
          for (const target of chosen) args.forEach((labels, i) => target.params[i]?.forEach((param) => add(locals.get(target), param, labels)));
          const returned = merge(...chosen.map((t) => returns.get(t) ?? none));
          return chosen.length ? merge(returned, ...args.filter((labels) => [...labels].some(([, via]) => via === where(node.childForFieldName("arguments"))) ), directSources(node, args)) : merge(receiver, ...args);
        }
        if (type === "macro_invocation") {
          const text = node.text;
          if (/^vec!\s*\[[^;]*;/u.test(text)) {
            const size = text.slice(text.lastIndexOf(";") + 1, -1);
            sink(node, "allocation", merge(...[...size.matchAll(/[a-z_][a-z0-9_]*/gu)].map((m) => scope.get(m[0]) ?? fields.get(m[0]) ?? none)));
          }
          return none;
        }
        if (type === "let_declaration" || type === "let_condition") {
          const labels = visit(node.childForFieldName("value"));
          for (const name of names(node.childForFieldName("pattern"))) add(scope, name, labels);
          visit(node.childForFieldName("alternative"));
          return none;
        }
        if (type === "field_initializer") {
          const labels = visit(node.childForFieldName("value"));
          add(fields, node.childForFieldName("field")?.text ?? node.namedChildren[0].text, labels);
          return labels;
        }
        if (type === "shorthand_field_initializer") {
          const labels = scope.get(node.text) ?? none;
          add(fields, node.text, labels);
          return labels;
        }
        if (type === "for_expression") {
          const value = node.childForFieldName("value");
          const labels = visit(value);
          if (/\.\.|repeat|successors|from_fn/u.test(value.text)) sink(node, "loop", labels);
          for (const name of names(node.childForFieldName("pattern"))) add(scope, name, labels);
          visit(node.childForFieldName("body"));
          return none;
        }
        if (type === "while_expression") {
          sink(node, "loop", visit(node.childForFieldName("condition")));
          visit(node.childForFieldName("body"));
          return none;
        }
        if (type === "range_expression") {
          const labels = merge(...node.namedChildren.map(visit));
          if (node.parent && node.parent.type !== "match_pattern") sink(node, "range", labels);
          return labels;
        }
        if (type === "type_cast_expression") {
          const labels = visit(node.childForFieldName("value"));
          if (/^(usize|u8|u16|u32|u64|i16|i32|i64|isize)$/u.test(node.childForFieldName("type").text)) sink(node, "cast", labels);
          return labels;
        }
        return merge(...node.namedChildren.map(visit));
      };
      const directSources = (node, args) => merge(...node.childForFieldName("arguments").namedChildren.flatMap((a, i) => (a.type === "string_literal" ? [args[i]] : [])));
      add(returns, fn, visit(fn.body));
      for (const inner of fn.body.descendantsOfType("return_expression")) add(returns, fn, visit(inner));
    }
  }
  return [...sinks].map(([key, text]) => {
    const [label, at, kind] = key.split("\t");
    return { label, at, kind, text };
  });
}

const rank = { loop: 0, allocation: 0, range: 0, cast: 1 };
const lines = ["# Design-case inputs without a declared range that reach a loop, an allocation or an integer cast", "", `Written by \`rustB-driving-inputs.mjs\` (static, over-approximate: values are followed through bindings, field names, calls and returns by name; a \`.min()\`/\`.clamp()\` with constant bounds ends the trail). Check each site before declaring a range. A miss is possible where a key is built at run time.`, ""];
for (const { norm, total, open, hits } of sections) {
  const keys = [...new Set(hits.sort((a, b) => rank[a.kind] - rank[b.kind]).map((h) => h.label))];
  const driving = keys.filter((key) => hits.some((h) => h.label === key && rank[h.kind] === 0));
  lines.push(`## ${norm}`, "", `${total} number inputs, ${open} without a range; ${driving.length} of those reach a loop or allocation, ${keys.length - driving.length} more only an integer cast.`, "");
  for (const key of keys) {
    const mine = hits.filter((h) => h.label === key);
    lines.push(`- \`${key}\`${driving.includes(key) ? "" : " (cast only)"}: ${mine.slice(0, 4).map((h) => `${h.kind} \`${h.at}\``).join(", ")}${mine.length > 4 ? `, +${mine.length - 4} more` : ""}`);
  }
  if (keys.length) lines.push("");
}
writeFileSync(join(TICKET, "design-case-driving-inputs-2026-12-23.md"), `${lines.join("\n")}\n`);
for (const { norm, open, hits } of sections) console.log(norm, open, new Set(hits.filter((h) => rank[h.kind] === 0).map((h) => h.label)).size, new Set(hits.map((h) => h.label)).size, hits.length);
