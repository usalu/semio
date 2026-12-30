// 🔎️ Compares per picker (design case inputs and document fields) the offered values with the values the Rust calculation tells apart.
// usage, from the repository root: node rustB-design-case-choices.mjs <norm> ; a planted picker must be found or nothing is printed (exit 3).
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const require = createRequire(resolve("package.json"));
const Parser = require("web-tree-sitter");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const parse = (text) => parser.parse((index) => text.slice(index, index + 16384)).rootNode;
const norm = process.argv[2];
const artifacts = "✏️s/🔌️plugins/📕️norm/🗿️artifacts";
const root = join(artifacts, readdirSync(artifacts).find((name) => name.endsWith(norm)));
const sources = [];
const metadata = [];
const tables = [];
(function walk(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (/tests|oracles|🎬️scene|🖐️handcrafted|🚪️io|^target$|node_modules|🗑️/u.test(entry.name)) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.name.endsWith(".rs")) (/✏️editor|🧬️mutations|🔺️diff|📦️packages/u.test(path) ? metadata : sources).push([path.split("✳️any/")[1] ?? path, readFileSync(path, "utf8")]);
    else if (path.endsWith("📚️inputs/🔣️.json")) tables.push(JSON.parse(readFileSync(path, "utf8")));
    else if (entry.name === "🎲️field-metadata.json") metadata.push([path, readFileSync(path, "utf8")]);
  }
})(root);

const literal = (node) => (node?.type === "string_literal" || node?.type === "raw_string_literal" ? node.text.replace(/^r?#*"|"#*$/g, "") : node?.type === "integer_literal" || node?.type === "float_literal" ? String(Number.parseFloat(node.text.replaceAll("_", ""))) : undefined);
const all = (node, type, found = []) => {
  if (node.type === type) found.push(node);
  for (const child of node.namedChildren) all(child, type, found);
  return found;
};
const named = (node) => node.namedChildren.filter((c) => !c.type.includes("comment"));
const flat = (node) => node.text.replace(/\s+/g, " ").slice(0, 130);
const snake = (name) => name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

/** 🗺️ Functions, constants, enums, struct fields and entries of the sources. */
function index(files) {
  const model = { fns: new Map(), consts: new Map(), entries: [], enums: new Map(), fields: new Map(), choiceSpecs: [], trees: [], local: new Map() };
  for (const [file, text] of files) {
    const tree = parse(text);
    model.trees.push([file, tree]);
    model.local.set(file, new Map(all(tree, "const_item").map((c) => [c.childForFieldName("name").text, c.childForFieldName("value")])));
    const visit = (node) => {
      if (node.type === "mod_item" && /cfg\(test/.test(node.previousNamedSibling?.text ?? "")) return;
      if (node.type === "const_item" || node.type === "static_item") model.consts.set(node.childForFieldName("name").text, node.childForFieldName("value"));
      if (node.type === "function_item") {
        const name = node.childForFieldName("name").text;
        (model.fns.get(name) ?? model.fns.set(name, []).get(name)).push({ file, node });
      }
      if (node.type === "enum_item") model.enums.set(node.childForFieldName("name").text, all(node, "enum_variant").map((v) => v.childForFieldName("name").text));
      if (node.type === "field_declaration") {
        const name = node.childForFieldName("name").text;
        (model.fields.get(name) ?? model.fields.set(name, new Set()).get(name)).add(node.childForFieldName("type").text);
      }
      if (node.type === "struct_expression" && /(^|::)(Case)?Entry$/.test(node.childForFieldName("name").text)) {
        const fields = Object.fromEntries(node.childForFieldName("body").namedChildren.filter((c) => c.type === "field_initializer").map((c) => [c.childForFieldName("field")?.text ?? c.namedChildren[0].text, c.childForFieldName("value") ?? c.namedChildren.at(-1)]));
        if (fields.id && fields.eval) model.entries.push({ file, id: literal(fields.id) ?? fields.id.text, inputs: fields.inputs, eval: fields.eval });
      }
      if (node.type === "call_expression") {
        const callee = node.childForFieldName("function").text;
        const args = named(node.childForFieldName("arguments"));
        if (/(^|::)(entry_of|entry)$/.test(callee) && args.length >= 7 && literal(args[0])) model.entries.push({ file, id: literal(args[0]), inputs: args[5], eval: args.at(-1) });
        if (/InputSpec::choice$/.test(callee)) {
          let chain = node;
          let scope;
          while (chain.parent?.type === "field_expression" && chain.parent.parent?.type === "call_expression") {
            if (chain.parent.childForFieldName("field").text === "scope") scope = named(chain.parent.parent.childForFieldName("arguments"))[0];
            chain = chain.parent.parent;
          }
          let list = args[3];
          while (list && (list.type === "reference_expression" || list.type === "identifier")) list = list.type === "identifier" ? (model.local.get(file).get(list.text) ?? model.consts.get(list.text)) : list.childForFieldName("value");
          model.choiceSpecs.push({ keyNode: args[0], scopeNode: scope, file, values: list ? all(list, "call_expression").map((c) => literal(named(c.childForFieldName("arguments"))[0])).filter(Boolean) : [] });
        }
      }
      node.namedChildren.forEach(visit);
    };
    visit(tree);
  }
  for (const spec of model.choiceSpecs) Object.assign(spec, { key: text(model, spec.keyNode, spec.file), scope: text(model, spec.scopeNode, spec.file) ?? "" });
  return model;
}

/** 🔑️ The text a key or value expression stands for: a literal, a constant or one element of a constant list. */
function text(model, node, file) {
  if (!node) return undefined;
  if (node.type === "reference_expression") return text(model, node.childForFieldName("value"), file);
  const constant = (name) => model.local.get(file)?.get(name) ?? model.consts.get(name);
  if (node.type === "identifier" || node.type === "scoped_identifier") return literal(constant(node.text.split("::").at(-1)));
  if (node.type === "index_expression") {
    let list = constant(node.namedChildren[0].text);
    while (list?.type === "reference_expression") list = list.childForFieldName("value");
    return list && text(model, named(list)[Number(node.namedChildren[1].text)], file);
  }
  return literal(node);
}

/** 🩸️ Follows one value from the expression that reads it to every place that tells its values apart. */
function follow(model, node, where, out, seen) {
  const at = () => `${where.split("/").slice(-2).join("/")}:${node.startPosition.row + 1}`;
  let value = node;
  for (;;) {
    const parent = value.parent;
    if (!parent) return;
    if (["reference_expression", "parenthesized_expression", "try_expression", "type_cast_expression", "unary_expression"].includes(parent.type)) value = parent;
    else if (parent.type === "field_expression" && parent.parent?.type === "call_expression" && parent.childForFieldName("value").id === value.id) {
      const method = parent.childForFieldName("field").text;
      const args = named(parent.parent.childForFieldName("arguments"));
      if (/^(as_str|as_deref|as_ref|trim|clone|to_string|to_owned|copied|cloned|unwrap|expect|unwrap_or_default|to_ascii_lowercase|to_lowercase|to_ascii_uppercase|into|as_bytes|round|floor|abs)$/.test(method)) value = parent.parent;
      else if (/^(unwrap_or|unwrap_or_else)$/.test(method)) {
        if (literal(args[0]) !== undefined) out.fallbacks.add(literal(args[0]));
        value = parent.parent;
      } else if (/^(eq|ne|eq_ignore_ascii_case|starts_with|ends_with|contains|strip_prefix|strip_suffix|split|split_once|find)$/.test(method)) {
        for (const arg of args) if (literal(arg) !== undefined) out.partial.add(`${method}("${literal(arg)}") ${at()}`);
        if (!args.some((a) => literal(a) !== undefined)) out.opaque.add(`${at()} ${flat(parent.parent)}`);
        return;
      } else if (/^(map|map_or)$/.test(method) && /(as_str|as_deref|clone)$/.test(args.at(-1)?.text ?? "")) {
        if (method === "map_or" && literal(args[0]) !== undefined) out.fallbacks.add(literal(args[0]));
        value = parent.parent;
      } else if (/^(map|and_then|is_some_and|is_ok_and|map_or|filter|is_none_or)$/.test(method)) {
        const closure = args.at(-1);
        const name = closure?.type === "closure_expression" && closure.childForFieldName("parameters").namedChildren[0]?.text;
        if (name) taint(model, closure.childForFieldName("body"), name, where, out, seen);
        else if (closure) enter(model, closure.text, 0, where, out, seen) || out.opaque.add(`${at()} ${flat(parent.parent)}`);
        return;
      } else {
        out.opaque.add(`${at()} ${flat(parent.parent)}`);
        return;
      }
    } else break;
  }
  const parent = value.parent;
  if (parent.type === "match_expression" && parent.childForFieldName("value").id === value.id) return arms(parent, undefined, out, at());
  if (parent.type === "tuple_expression" && parent.parent?.type === "match_expression") return arms(parent.parent, named(parent).findIndex((c) => c.id === value.id), out, at());
  if (parent.type === "tuple_expression" && parent.parent?.type === "let_declaration") {
    const pattern = parent.parent.childForFieldName("pattern").namedChildren[named(parent).findIndex((c) => c.id === value.id)];
    if (pattern?.type === "identifier") return taint(model, parent.parent.parent, pattern.text, where, out, seen, parent.parent.endIndex);
  }
  if (parent.type === "binary_expression") {
    const operator = parent.childForFieldName("operator")?.type;
    const other = named(parent).find((c) => c.id !== value.id);
    if (operator === "==" || operator === "!=") {
      const side = text(model, other, where);
      if (side !== undefined) out.compared.set(side, `${at()} ${flat(parent.parent?.type === "let_condition" ? parent.parent.parent : parent.parent ?? parent)}`);
      else out.opaque.add(`${at()} ${flat(parent)}`);
    } else if (/^[<>]=?$/.test(operator)) out.partial.add(`${flat(parent)} ${at()}`);
    else if (operator !== "&&" && operator !== "||") out.opaque.add(`${at()} ${flat(parent)}`);
    return;
  }
  if (parent.type === "let_declaration" && parent.childForFieldName("value")?.id === value.id) {
    const pattern = parent.childForFieldName("pattern");
    if (pattern.type === "identifier") return taint(model, parent.parent, pattern.text, where, out, seen, parent.endIndex);
  }
  if (parent.type === "let_condition") {
    const pattern = parent.childForFieldName("pattern");
    const name = all(pattern, "identifier").at(-1)?.text;
    const texts = all(pattern, "string_literal");
    if (texts.length) return texts.forEach((t) => out.compared.set(literal(t), `${at()} ${flat(parent.parent)}`));
    if (name && !/^(Some|Ok)$/.test(name)) return taint(model, parent.parent, name, where, out, seen, parent.endIndex);
  }
  if (parent.type === "arguments") {
    const call = parent.parent;
    const position = named(parent).findIndex((c) => c.id === value.id);
    let callee = call.childForFieldName("function");
    if (callee.type === "field_expression" && callee.childForFieldName("field").text === "contains") {
      let list = callee.childForFieldName("value");
      while (list.type === "parenthesized_expression" || list.type === "reference_expression") list = list.namedChildren.at(-1);
      list = model.consts.get(list.text) ?? list;
      const texts = all(list, "string_literal");
      if (texts.length) return texts.forEach((t) => out.compared.set(literal(t), `${at()} ${flat(call.parent)}`));
    }
    if (/^(Some|Ok)$/.test(callee.text)) return follow(model, call, where, out, seen);
    const name = callee.type === "field_expression" ? callee.childForFieldName("field").text : callee.text;
    if (enter(model, name, position, where, out, seen)) return;
    out.opaque.add(`${at()} ${flat(call)}`);
    return;
  }
  if (parent.type === "token_tree" || node.parent?.type === "token_tree") return;
  out.opaque.add(`${at()} ${flat(parent)}`);
}

/** 📮️ The functions a path names, preferring the file of its module, then the caller's own file. */
function lookup(model, path, where) {
  const segments = path.split("::");
  const functions = model.fns.get(segments.at(-1)) ?? [];
  const module = segments.at(-2)?.replaceAll("_", "-");
  const inModule = module ? functions.filter((fn) => fn.file.endsWith(`${module}.rs`) || fn.file.split("/").at(-2)?.endsWith(module)) : [];
  if (inModule.length) return inModule;
  const own = functions.filter((fn) => fn.file === where);
  return own.length ? own : functions;
}

/** 🚪️ Continues inside every function of that name, at the parameter the value is handed to. */
function enter(model, name, position, where, out, seen) {
  let entered = false;
  for (const fn of lookup(model, name, where)) {
    const parameters = fn.node.childForFieldName("parameters").namedChildren.filter((p) => p.type === "parameter");
    const parameter = parameters[position]?.childForFieldName("pattern").text;
    if (!parameter) continue;
    entered = true;
    if (seen.has(`${fn.file}:${fn.node.startIndex}:${parameter}`)) continue;
    seen.add(`${fn.file}:${fn.node.startIndex}:${parameter}`);
    taint(model, fn.node.childForFieldName("body"), parameter, fn.file, out, seen);
  }
  return entered;
}

/** 🧵️ Follows every use of a local name, and finds it inside macros. */
function taint(model, body, name, where, out, seen, from = 0) {
  const visit = (node) => {
    if (node.type === "identifier" && node.text === name && node.startIndex >= from && !["parameters", "closure_parameters", "tuple_struct_pattern"].includes(node.parent.type) && !(node.parent.type === "let_declaration" && node.parent.childForFieldName("pattern")?.id === node.id)) follow(model, node, where, out, seen);
    if (node.type === "macro_invocation") macro(node, name, where, out);
    node.namedChildren.forEach(visit);
  };
  visit(body);
}

/** 🧩️ A matches! or format! over the value. */
function macro(node, name, where, out) {
  const head = new RegExp(`^matches!\\s*\\(\\s*[&*]*(?:[\\w.]*\\.)?${name}\\b(?:\\.\\w+\\(\\))*\\s*,`);
  if (!head.test(node.text)) return;
  for (const text of node.text.replace(head, "").matchAll(/"([^"]*)"/g)) out.compared.set(text[1], `${where.split("/").at(-2)}:${node.startPosition.row + 1} ${flat(node)}`);
}

/** 🌿️ The literals of the match arms and what every other value gets. */
function arms(match, position, out, at) {
  for (const arm of named(match.childForFieldName("body")).filter((c) => c.type === "match_arm")) {
    let pattern = arm.childForFieldName("pattern").namedChildren[0];
    if (position !== undefined && pattern?.type === "tuple_pattern") pattern = pattern.children.filter((c) => !["(", ",", ")"].includes(c.type))[position];
    const value = arm.childForFieldName("value");
    const texts = pattern ? [...all(pattern, "string_literal"), ...all(pattern, "integer_literal")] : [];
    for (const text of texts) out.compared.set(literal(text), `${at} "${literal(text)}" => ${flat(value)}`);
    if (!texts.length) out.otherwise.add(`${at} ${flat(arm)}`);
  }
}

/** 🧺️ Everything the calculation does with the reads of one input key, reachable from one evaluator. */
function consumption(model, bodies, key) {
  const out = { read: new Set(), compared: new Map(), otherwise: new Set(), fallbacks: new Set(), partial: new Set(), opaque: new Set() };
  const seen = new Set();
  const queue = bodies.map((body) => ({ ...body, names: [] }));
  const handed = new Set();
  for (const { node, file, names } of queue) {
    const isKey = (arg) => arg && (text(model, arg, file) === key || names.includes(arg.text));
    for (const call of all(node, "call_expression")) {
      let callee = call.childForFieldName("function");
      if (callee.type === "generic_function") callee = callee.childForFieldName("function");
      const args = named(call.childForFieldName("arguments"));
      const method = callee.type === "field_expression" ? callee.childForFieldName("field").text : callee.text.split("::").at(-1);
      const position = callee.type === "field_expression" && isKey(args[0]) ? 0 : args.findIndex(isKey);
      const indexed = callee.type === "identifier" && args.length === 1 && args[0].type === "integer_literal" && node.text.match(new RegExp(`let ${method} = (?:move )?\\|(\\w+)(?:: \\w+)?\\|[^;]*?\\b([A-Z_]+)\\[\\1\\]`));
      if (indexed) {
        let list = model.local.get(file)?.get(indexed[2]);
        while (list?.type === "reference_expression") list = list.childForFieldName("value");
        if (!list || text(model, named(list)[Number(args[0].text)], file) !== key) continue;
        out.read.add(`${file.split("/").at(-2)}:${call.startPosition.row + 1}`);
        follow(model, call, file, out, seen);
        continue;
      }
      if (position < 0) continue;
      if (callee.type !== "field_expression" || position > 0) {
        const local = new RegExp(`let ${method} = (move )?\\|`).test(node.text);
        let entered = false;
        for (const fn of local ? [] : lookup(model, callee.text, file)) {
          const parameter = fn.node.childForFieldName("parameters").namedChildren.filter((c) => c.type === "parameter")[position]?.childForFieldName("pattern").text;
          if (!parameter) continue;
          entered = true;
          if (handed.has(`${fn.file}:${fn.node.startIndex}:${parameter}`)) continue;
          handed.add(`${fn.file}:${fn.node.startIndex}:${parameter}`);
          queue.push({ file: fn.file, node: fn.node.childForFieldName("body"), names: [parameter] });
        }
        if (entered || !(local || /text|str|choice|answer|value|get|is/i.test(method))) continue;
      }
      if (/^(insert|push|with_s|with_n|with_text|with_number|set|remove|contains_key|ask|require|missing)$/.test(method)) continue;
      out.read.add(`${file.split("/").at(-2)}:${call.startPosition.row + 1}`);
      if (method === "is" && literal(args[1]) !== undefined) out.compared.set(literal(args[1]), `${file.split("/").at(-2)}:${call.startPosition.row + 1} ${flat(call.parent)}`);
      else {
        if (args.length > 1 && literal(args[1]) !== undefined) out.fallbacks.add(literal(args[1]));
        follow(model, call, file, out, seen);
      }
    }
  }
  if (!out.read.size && queue.some(({ node }) => all(node, "string_literal").some((n) => literal(n) === key))) out.indirect = true;
  return out;
}

/** 🕸️ The bodies an evaluator reaches through calls by name. */
function reachable(model, start) {
  const bodies = new Set([start]);
  for (const body of bodies) {
    for (const call of all(body.node, "call_expression")) {
      let callee = call.childForFieldName("function");
      if (callee.type === "generic_function") callee = callee.childForFieldName("function");
      const name = callee.type === "field_expression" ? callee.childForFieldName("field").text : callee.text;
      if (callee.type === "field_expression" && !/^(self|c|case)$/.test(callee.childForFieldName("value").text)) continue;
      for (const fn of lookup(model, name, body.file)) bodies.add(fn);
    }
    for (const argument of all(body.node, "arguments").flatMap(named)) {
      if (argument.type !== "identifier" && argument.type !== "scoped_identifier") continue;
      for (const fn of model.fns.get(argument.text.split("::").at(-1)) ?? []) if (fn.file === body.file) bodies.add(fn);
    }
  }
  return [...bodies];
}

const same = (a, b) => a === b || a.toLowerCase() === b.toLowerCase() || (a !== "" && b !== "" && Number(a) === Number(b));
const has = (list, value) => [...list].some((item) => same(item, value));
/** ⚖️ One report block for a picker, or nothing where every offered value is told apart. */
function judge(label, offered, found) {
  const compared = [...found.compared.keys()];
  const unnamed = offered.filter((value) => !has(compared, value));
  const extra = compared.filter((value) => !has(offered, value) && value !== "");
  const lines = [];
  if (!found.read.size) lines.push(found.indirect ? "  (d) not followed: the key is only listed in the evaluator" : "  (d) never read");
  else if (!compared.length && !found.partial.size && !found.opaque.size) lines.push("  (d) read, never told apart");
  else if (compared.length || found.partial.size) {
    if (unnamed.length > (found.otherwise.size || compared.length ? 1 : 0) || (unnamed.length && found.otherwise.size)) lines.push(`  unnamed: ${unnamed.join(" | ")}`);
    if (extra.length) lines.push(`  (c) named but not offered: ${extra.join(" | ")}`);
  }
  if (!lines.length) return [];
  return [label, `  offered: ${offered.join(" | ")}`, ...lines, `  named: ${compared.join(" | ")}`, ...[...found.otherwise].slice(0, 4).map((t) => `  else: ${t}`), ...[...found.fallbacks].map((t) => `  fallback: ${t}`), ...[...found.partial].slice(0, 4).map((t) => `  partial: ${t}`), ...[...found.opaque].slice(0, 3).map((t) => `  opaque: ${t}`), ...[...found.compared.values()].slice(0, 3).map((t) => `  e.g. ${t}`)];
}

/** 🗳️ Design case pickers: every entry against the offered list of each of its choice inputs. */
function designCases(model, tables) {
  const rows = [...tables.flatMap((t) => t.inputs).filter((r) => r.choices?.length).map((r) => ({ key: r.key, scope: r.scope ?? "", values: r.choices.map((c) => String(c.value ?? c)) })), ...model.choiceSpecs.filter((r) => r.values.length)];
  const offeredOf = (node) => {
    let value = node;
    for (let hops = 0; value && hops < 3; hops++) {
      if (value.type === "identifier") value = model.consts.get(value.text);
      else if (value.type === "reference_expression") value = value.childForFieldName("value");
      else break;
    }
    return value?.type === "array_expression" ? named(value).map(literal).filter(Boolean) : undefined;
  };
  const blocks = new Map();
  let pickers = 0;
  let unreadable = 0;
  if (!model.entries.length) {
    const bodies = [...model.fns.values()].flat();
    for (const row of rows) {
      pickers++;
      const block = judge("", row.values, consumption(model, bodies, row.key));
      if (block.length) blocks.set(`${row.key}${row.scope}`, { key: row.key, text: block.slice(1).join("\n"), ids: [row.scope || "all"] });
    }
  }
  for (const entry of model.entries) {
    const keys = offeredOf(entry.inputs);
    if (!keys) {
      unreadable++;
      continue;
    }
    let starts;
    if (entry.eval.type === "closure_expression") starts = [{ file: entry.file, node: entry.eval }];
    else {
      const functions = model.fns.get(entry.eval.text.split("::").at(-1)) ?? [];
      starts = lookup(model, entry.eval.text, entry.file);
    }
    const bodies = [...new Set(starts.flatMap((start) => reachable(model, start)))];
    for (const key of keys) {
      const candidates = rows.filter((r) => r.key === key);
      const row = candidates.find((r) => r.scope.split(",").includes(entry.id)) ?? candidates.find((r) => r.scope === "");
      if (!row) continue;
      pickers++;
      const block = judge("", row.values, consumption(model, bodies, key));
      if (!block.length) continue;
      const text = block.slice(1).join("\n");
      const group = blocks.get(`${key}\n${text}`) ?? blocks.set(`${key}\n${text}`, { key, text, ids: [] }).get(`${key}\n${text}`);
      group.ids.push(entry.id);
    }
  }
  return { pickers, unreadable, lines: [...blocks.values()].map((g) => `DESIGN ${g.key} [${g.ids.join(" ")}]\n${g.text}`) };
}

/** 🗂️ Offered values per document field path, from the field metadata. */
function documentPickers(files) {
  const paths = new Map();
  let loose = 0;
  const add = (path, values) => values.length && paths.set(path, [...new Set([...(paths.get(path) ?? []), ...values])]);
  for (const [file, text] of files) {
    if (file.endsWith(".json")) {
      for (const field of JSON.parse(text).fields) add(field.path, (field.choices ?? []).map((c) => String(c.value ?? c)));
      continue;
    }
    if (!/NormFieldChoice|FieldSpec::choice/.test(text)) continue;
    const values = (chunk) => [...chunk.matchAll(/(?:(?<![:\w])choice\(|\bvalue:\s*|InputChoice::new\()\s*"([^"]*)"/g)].map((m) => m[1]);
    const consts = new Map([...text.matchAll(/const ([A-Z0-9_]+)\s*:\s*&(?:'static\s*)?\[[^\]]*\]\s*=\s*&\[([\s\S]*?)\];/g)].map((m) => [m[1], values(m[2])]));
    const used = new Set();
    let pending = [];
    for (const line of text.split("\n")) {
      if (/^\s*(pub(\([a-z]+\))? )?const [A-Z0-9_]+\s*:/.test(line)) continue;
      const head = line.match(/^\s*\(?\s*("[\w.\[\]-]+"(?:\s*\|\s*"[\w.\[\]-]+")*)\s*(=>|,)/);
      if (head) pending = [...head[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
      const names = [...line.matchAll(/\b([A-Z][A-Z0-9_]+)\b/g)].map((m) => m[1]).filter((n) => consts.has(n));
      const inline = /FieldSpec::choice|NormFieldChoice \{/.test(line) ? values(line) : [];
      if (!names.length && !inline.length) continue;
      for (const path of pending) add(path, [...inline, ...names.flatMap((n) => consts.get(n))]);
      names.forEach((n) => used.add(n));
      if (!pending.length) loose++;
    }
    loose += [...consts.keys()].filter((n) => !used.has(n)).length;
  }
  if (process.env.RUSTB_PATHS) console.error([...paths].map(([p, v]) => `${p}=${v.join("|")}`).join("\n"));
  return { paths, loose };
}

/** 🧾️ Document pickers: each field name against every use of it in the calculation. */
function documents(model, files) {
  const { paths, loose } = documentPickers(files);
  const leaves = new Map();
  for (const [path, values] of paths) {
    if (/(^|\.)cases\b/.test(path)) continue;
    const leaf = snake(path.split(".").at(-1).replace(/\[.*?\]/g, ""));
    const group = leaves.get(leaf) ?? leaves.set(leaf, []).get(leaf);
    group.push({ path, values });
  }
  const lines = [];
  for (const [leaf, group] of leaves) {
    const offered = [...new Set(group.flatMap((g) => g.values))];
    const label = `DOCUMENT ${group.map((g) => g.path).join(" ")}`;
    const types = [...(model.fields.get(leaf) ?? [])].map((t) => t.replace(/^(Option|Vec)<(.*)>$/, "$2").split("::").at(-1));
    const enums = types.filter((t) => model.enums.has(t));
    for (const name of enums) {
      for (const [file, tree] of model.trees) {
        for (const match of all(tree, "match_expression")) {
          const patterns = named(match.childForFieldName("body")).filter((c) => c.type === "match_arm").map((c) => c.childForFieldName("pattern").text);
          const listed = model.enums.get(name).filter((v) => patterns.some((p) => new RegExp(`\\b${name}::${v}\\b`).test(p)));
          const rest = model.enums.get(name).filter((v) => !listed.includes(v));
          if (listed.length && rest.length && patterns.some((p) => /^(_|other|[a-z]\w*)\b/.test(p))) lines.push(`${label}\n  enum ${name}: ${rest.join(" | ")} fall into the catch-all ${file.split("/").slice(-2).join("/")}:${match.startPosition.row + 1} ${flat(match)}`);
        }
      }
    }
    if (types.length && types.every((t) => model.enums.has(t) || t === "bool")) continue;
    const found = { read: new Set(), compared: new Map(), otherwise: new Set(), fallbacks: new Set(), partial: new Set(), opaque: new Set() };
    const seen = new Set();
    for (const [file, tree] of model.trees) {
      for (const access of all(tree, "field_expression")) {
        if (access.childForFieldName("field").text !== leaf || (access.parent.type === "call_expression" && access.parent.childForFieldName("function").id === access.id)) continue;
        if (access.parent.type === "assignment_expression" && access.parent.childForFieldName("left").id === access.id) continue;
        found.read.add(`${file}:${access.startPosition.row + 1}`);
        follow(model, access, file, found, seen);
      }
      for (const inner of all(tree, "macro_invocation")) macro(inner, leaf, file, found);
    }
    lines.push(...judge(label, offered, found).join("\n").split("\u0000").filter(Boolean));
  }
  return { pickers: paths.size, loose, lines };
}

const PLANT = `
const KEYS: &[&str] = &["zz_none", "zz_indexed"];
const ZZ_LIST: &[NormFieldChoice] = &[choice("x", "x", "x")];
fn zz_parse(t: &str) -> f64 { match t { "a" => 1.0, _ => 0.0 } }
fn zz_read(c: &Case, key: &str) -> f64 { match c.s(key) { "m" => 1.0, _ => 0.0 } }
fn zz_eval(c: &Case) -> R { zz_read(c, "zz_handed"); let read = |key| c.so(key, ""); match read("zz_closure") { "r" => 1.0, _ => 0.0 }; let at = |index: usize| c.values.texts.get(KEYS[index]); if at(1) == "w" {} let kind = c.so("zz_kind", "a"); let (w, t) = (1.0, c.so("zz_tuple", "h")); let f = zz_parse(kind.trim()) + match t { "h" => w, _ => 0.0 }; if c.so("zz_set", "b") == "b" { f } else { f + 1.0 } }
const ZZ: Entry = Entry { id: "ZZ-99", part: "p", inputs: &["zz_kind", "zz_set", "zz_idle", "zz_tuple", "zz_handed", "zz_closure", "zz_indexed"], eval: zz_eval };
`;
const planted = designCases(index([["zz/planted.rs", PLANT]]), [{ inputs: [{ key: "zz_kind", choices: ["a", "u", "v"] }, { key: "zz_set", choices: ["b", "c", "d"] }, { key: "zz_idle", choices: ["p", "q"] }, { key: "zz_tuple", choices: ["h", "i", "j"] }, { key: "zz_handed", choices: ["m", "n", "o"] }, { key: "zz_closure", choices: ["r", "s", "t"] }, { key: "zz_indexed", choices: ["w", "x", "y"] }] }]).lines.join("\n");
const missed = [/zz_kind[^]*unnamed: u \| v/, /zz_set[^]*unnamed: c \| d/, /zz_idle[^]*\(d\) never read/, /zz_tuple[^]*unnamed: i \| j/, /zz_handed[^]*unnamed: n \| o/, /zz_closure[^]*unnamed: s \| t/, /zz_indexed[^]*unnamed: x \| y/].filter((pattern) => !pattern.test(planted));
if (missed.length) {
  console.error(`planted picker not found: ${missed.join(" ")}\n${planted}`);
  process.exit(3);
}
const model = index(sources);
const design = designCases(model, tables);
const document = documents(model, [...sources.filter(([, text]) => /NormFieldChoice/.test(text)), ...metadata]);
for (const line of [...design.lines, ...document.lines]) console.log(line);
console.error(`${norm}: ${design.pickers} design pickers over ${model.entries.length} entries (${design.unreadable} input lists unreadable), ${design.lines.length} design blocks; ${document.pickers} document picker paths (${document.loose} choice lists without path), ${document.lines.length} document blocks`);
