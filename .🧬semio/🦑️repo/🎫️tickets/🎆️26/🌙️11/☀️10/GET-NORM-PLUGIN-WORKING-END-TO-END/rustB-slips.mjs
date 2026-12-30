/** 🩹️ Reads the closure of the norm workspaces for undeclared crates, names outside use lists, struct fields and arity: `node rustB-slips.mjs <tree> [plant.json]`. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";

const require = createRequire(join(resolve(import.meta.dirname, "../../../../../../.."), "package.json"));
const Parser = require("web-tree-sitter");
const { parse: toml } = require("smol-toml");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));

const ROOT = resolve(process.argv[2]);
const PLANTS = process.argv[3] ? JSON.parse(readFileSync(process.argv[3], "utf8")) : [];
const PLUGIN = join(ROOT, "✏️s/🔌️plugins/📕️norm");
const read = (path) => PLANTS.reduce((text, [file, from, to]) => (path.endsWith(file) ? (text.includes(from) ? text.replace(from, () => to) : (console.error("plant not applied", file, from), text)) : text), readFileSync(path, "utf8"));
const short = (path) => path.replace(ROOT + "/", "");
const findings = new Map();
const report = (check, file, line, message) => findings.set(`${check} ${short(file)}:${line} ${message}`, true);

const manifests = new Map();
const manifest = (dir) => manifests.get(dir) ?? manifests.set(dir, toml(read(join(dir, "Cargo.toml")))).get(dir);
const workspaceOf = (dir) => {
  const own = manifest(dir).package?.workspace;
  if (own) return resolve(dir, own);
  for (let base = dir; base !== dirname(base); base = dirname(base)) if (existsSync(join(base, "Cargo.toml")) && manifest(base).workspace) return base;
  return ROOT;
};
const crates = new Map();
function crateAt(dir) {
  if (crates.has(dir)) return crates.get(dir);
  const own = manifest(dir);
  const crate = { dir, name: own.package.name, ident: (own.lib?.name ?? own.package.name).replaceAll("-", "_"), table: own.features ?? {}, edges: [], features: new Set(), member: false, lib: resolve(dir, own.lib?.path ?? "src/lib.rs"), macros: own.lib?.["proc-macro"] === true };
  crates.set(dir, crate);
  const space = workspaceOf(dir);
  for (const [when, table] of [[null, own], ...Object.entries(own.target ?? {})])
    for (const kind of ["dependencies", "build-dependencies", "dev-dependencies"])
      for (const [key, value] of Object.entries(table[kind] ?? {})) {
        let spec = typeof value === "string" ? {} : value;
        let base = dir;
        if (spec.workspace) {
          const shared = manifest(space).workspace?.dependencies?.[key];
          spec = { ...(typeof shared === "string" ? {} : shared), optional: value.optional, features: [...(shared?.features ?? []), ...(value.features ?? [])] };
          base = space;
        }
        const path = spec.path ? resolve(base, spec.path) : null;
        const found = path && existsSync(join(path, "Cargo.toml")) ? path : null;
        if (path && !found) report("1-manifest", join(dir, "Cargo.toml"), 1, `dependency ${key} has no manifest at ${short(path)}`);
        crate.edges.push({ renamed: spec.package !== undefined, key: key.replaceAll("-", "_"), name: key, path: found, when, kind, optional: spec.optional === true, defaults: spec["default-features"] !== false, features: spec.features ?? [] });
      }
  return crate;
}

const HOST = { target_os: "macos", target_arch: "aarch64", target_family: "unix", target_env: "", target_vendor: "apple", target_pointer_width: "64", target_endian: "little" };
function condition(text, features) {
  const tokens = text.match(/"[^"]*"|\w+|[(),=]/g) ?? [];
  let at = 0;
  const one = () => {
    const word = tokens[at++];
    if (["all", "any", "not"].includes(word) && tokens[at] === "(") {
      at++;
      const parts = [];
      while (at < tokens.length && tokens[at] !== ")") {
        parts.push(one());
        if (tokens[at] === ",") at++;
      }
      at++;
      if (word === "not") return parts[0] === null ? null : !parts[0];
      const [decides, other] = word === "all" ? [false, true] : [true, false];
      return parts.includes(decides) ? decides : parts.includes("test") ? "test" : parts.includes(null) ? null : other;
    }
    if (tokens[at] === "=") {
      const value = tokens[(at += 2) - 1].slice(1, -1);
      if (word === "feature") return features.has(value);
      return word in HOST ? HOST[word] === value : null;
    }
    return word === "unix" ? true : word === "windows" ? false : word === "test" ? "test" : null;
  };
  const value = one();
  return value === "test" ? "test" : value;
}

const applies = (edge) => !edge.when || condition(edge.when.replace(/^cfg\(([\s\S]*)\)$/, "$1"), new Set()) !== false;
const enabled = (crate, edge) => {
  const requests = [...crate.features].flatMap((feature) => crate.table[feature] ?? []);
  return !edge.optional || requests.includes(`dep:${edge.name}`) || crate.features.has(edge.name) || requests.some((request) => request.startsWith(`${edge.name}/`));
};
function unify(dir, features) {
  const crate = crateAt(dir);
  const first = !crate.seen;
  crate.seen = true;
  const before = crate.features.size;
  const enable = (feature) => {
    if (crate.features.has(feature)) return;
    crate.features.add(feature);
    for (const next of crate.table[feature] ?? []) if (!next.includes("/") && !next.startsWith("dep:")) enable(next);
  };
  features.forEach(enable);
  if (!first && crate.features.size === before) return;
  const requests = [...crate.features].flatMap((feature) => crate.table[feature] ?? []);
  for (const edge of crate.edges) {
    if (!edge.path || !applies(edge) || (edge.kind === "dev-dependencies" && !crate.member) || !enabled(crate, edge)) continue;
    const through = requests.filter((request) => request.includes("/") && request.split("/")[0].replace("?", "") === edge.name).map((request) => request.split("/")[1]);
    unify(edge.path, [...edge.features, ...through, ...(edge.defaults ? ["default"] : [])]);
  }
}

const artifacts = join(PLUGIN, "🗿️artifacts");
const spaces = [PLUGIN, ...readdirSync(artifacts).map((name) => join(artifacts, name)).filter((dir) => existsSync(join(dir, "Cargo.toml")))];
const members = spaces.flatMap((space) => (manifest(space).workspace?.members ?? []).map((path) => resolve(space, path))).filter((dir) => existsSync(join(dir, "Cargo.toml")));
for (const dir of members) crateAt(dir).member = true;
for (const dir of members) unify(dir, ["default"]);

const structs = new Map();
const variants = new Map();
const methods = new Map();
const assoc = new Map();
const traits = new Map();
const impls = [];
const uses = [];
const roots = [];
const inMacros = new Set();
let checking = false;
let sites = 0;
const add = (map, key, value) => (map.get(key) ?? map.set(key, []).get(key)).push(value);

const module = (crate, name, parent, test) => ({ crate, name, parent, test, items: new Map(), globs: [], open: false, gated: new Map() });

function attributes(node) {
  const found = [];
  for (let prior = node.previousNamedSibling; prior && (prior.type === "attribute_item" || prior.type.includes("comment")); prior = prior.previousNamedSibling) if (prior.type === "attribute_item") found.push(prior.text);
  return found;
}
function guard(node, crate) {
  let test = false;
  let only = false;
  for (const attribute of attributes(node)) {
    const cfg = attribute.match(/^#\[cfg\(([\s\S]*)\)\]$/);
    if (cfg) {
      const value = condition(cfg[1], crate.features);
      if (value === false) return { off: cfg[1] };
      if (value === "test") test = only = true;
    }
    if (/^#\[(test|bench)\b|^#\[\w+::test\b/.test(attribute)) test = true;
  }
  return { test, only };
}

const comment = (node) => node.type.includes("comment") || node.type === "attribute_item";
const real = (node) => node.namedChildren.filter((child) => !comment(child));

function useTree(node, prefix, out) {
  if (!node) return;
  if (node.type === "use_list") for (const child of real(node)) useTree(child, prefix, out);
  else if (node.type === "scoped_use_list") useTree(node.childForFieldName("list"), [...prefix, ...(node.childForFieldName("path")?.text.replace(/\s/g, "").split("::") ?? [""])], out);
  else if (node.type === "use_as_clause") {
    const path = [...prefix, ...node.childForFieldName("path").text.replace(/\s/g, "").split("::")];
    if (path.at(-1) === "self") path.pop();
    out.push({ path, alias: node.childForFieldName("alias").text });
  }
  else if (node.type === "use_wildcard") out.push({ path: [...prefix, ...(node.namedChildren.find((child) => !comment(child))?.text.replace(/\s/g, "").split("::") ?? [])], glob: true });
  else {
    const path = [...prefix, ...node.text.replace(/\s/g, "").split("::")];
    if (path.at(-1) === "self") path.pop();
    out.push({ path, alias: path.at(-1) });
  }
}

const parameters = (node, crate) => {
  const list = node.childForFieldName("parameters");
  const all = list ? list.namedChildren.filter((child) => child.type === "parameter" || child.type === "self_parameter" || child.type === "variadic_parameter" || (list.parent.type === "function_signature_item" && /type|identifier/.test(child.type) && !comment(child))) : [];
  const live = all.filter((child) => !guard(child, crate).off);
  const self = live.length && (live[0].type === "self_parameter" || live[0].childForFieldName?.("pattern")?.text === "self");
  return { self: Boolean(self), count: live.length - (self ? 1 : 0) };
};
const fieldsOf = (body, crate) => {
  if (!body) return [];
  if (body.type === "ordered_field_declaration_list") return null;
  return body.namedChildren.filter((child) => child.type === "field_declaration").map((child) => ({ name: child.childForFieldName("name").text, optional: attributes(child).some((attribute) => /^#\[cfg\(/.test(attribute)) }));
};

function walk(mod, list, file, dir, test, inline = false) {
  const crate = mod.crate;
  for (const node of list) {
    if (comment(node)) continue;
    const gate = guard(node, crate);
    const name = node.childForFieldName("name")?.text;
    if (gate.off) {
      if (name) mod.gated.set(name, gate.off);
      const gone = [];
      if (node.type === "use_declaration") useTree(node.childForFieldName("argument"), [], gone);
      for (const use of gone) if (use.alias) mod.gated.set(use.alias, gate.off);
      continue;
    }
    const under = test || gate.test;
    const included = node.text.match(/^include!\s*\(\s*"([^"]+)"\s*\)/)?.[1];
    if (included) {
      const found = resolve(dirname(file), included);
      if (existsSync(found)) source(mod, found, dirname(found), under);
      else report("1-module", file, node.startPosition.row + 1, `included file ${included} is missing`);
      continue;
    }
    if (checking && node.type !== "mod_item") {
      if (node.type !== "use_declaration" && node.type !== "extern_crate_declaration" && node.type !== "macro_definition" && node.type !== "foreign_mod_item") scan(mod, node, file, under, node.type === "impl_item" ? node.childForFieldName("type").text.replace(/<[\s\S]*$/, "").split("::").at(-1) : null);
      continue;
    }
    const open = node.namedChildren.some((child) => child.type === "visibility_modifier");
    const item = (entry) => add(mod.items, name, { public: open, only: gate.only, ...entry });
    for (const attribute of attributes(node)) {
      const derive = attribute.match(/^#\[proc_macro_derive\(\s*(\w+)/)?.[1];
      if (derive) add(mod.items, derive, { kind: "macro", public: true });
    }
    if (node.type === "use_declaration") {
      const out = [];
      useTree(node.childForFieldName("argument"), [], out);
      for (const use of out) {
        const record = { ...use, mod, file, line: node.startPosition.row + 1, test: under, public: open };
        uses.push(record);
        if (use.glob) mod.globs.push(record);
        else if (use.alias !== "_") add(mod.items, use.alias, { kind: "use", use: record, public: open });
      }
    } else if (node.type === "extern_crate_declaration") {
      add(mod.items, node.childForFieldName("alias")?.text ?? name, { kind: "use", use: { path: ["", name], mod }, public: open });
    } else if (node.type === "mod_item") {
      const key = `${file}:${node.startIndex}`;
      mod.children ??= new Map();
      const child = checking ? mod.children.get(key) : mod.children.set(key, module(crate, name, mod, under)).get(key);
      if (!child) continue;
      if (!checking) item({ kind: "mod", module: child });
      const path = attributes(node).map((attribute) => attribute.match(/^#\s*\[\s*path\s*=\s*"([^"]*)"/)?.[1]).find(Boolean);
      const body = node.childForFieldName("body");
      const base = inline ? dir : dirname(file);
      if (body?.hasError) child.open = true;
      if (body) walk(child, body.namedChildren, file, path ? resolve(base, path) : join(dir, name), under, true);
      else {
        const found = path ? resolve(base, path) : [join(dir, `${name}.rs`), join(dir, name, "mod.rs")].find(existsSync);
        if (!found || !existsSync(found)) report("1-module", file, node.startPosition.row + 1, `module ${name} has no file`);
        else source(child, found, path || found.endsWith("mod.rs") ? dirname(found) : join(dir, name), under);
      }
    } else if (node.type === "macro_definition") {
      for (const match of node.text.matchAll(/\b(?:fn|struct)\s+(\w+)/g)) inMacros.add(match[1]);
      item({ kind: "macro" });
      if (attributes(node).some((attribute) => attribute.includes("macro_export"))) add(load(crate).items, name, { kind: "macro", public: true });
    } else if (node.type === "expression_statement" || node.type === "macro_invocation") {
      for (const match of node.text.matchAll(/\bstruct\s+(\w+)/g)) inMacros.add(match[1]);
      mod.open = true;
    } else if (node.type === "foreign_mod_item") {
      for (const inner of node.childForFieldName("body")?.namedChildren ?? []) if (inner.childForFieldName("name")) add(mod.items, inner.childForFieldName("name").text, { kind: "foreign", public: inner.text.startsWith("pub") });
    } else if (node.type === "impl_item") {
      const type = node.childForFieldName("type").text.replace(/<[\s\S]*$/, "").split("::").at(-1);
      const trait = node.childForFieldName("trait")?.text.replace(/<[\s\S]*$/, "").split("::").at(-1);
      const own = [];
      for (const inner of node.childForFieldName("body")?.namedChildren ?? []) {
        if (inner.type !== "function_item" || guard(inner, crate).off) continue;
        const entry = { name: inner.childForFieldName("name").text, ...parameters(inner, crate), file, line: inner.startPosition.row + 1 };
        own.push(entry);
        add(methods, entry.name, entry);
        add(assoc, `${type}::${entry.name}`, entry);
      }
      if (trait) impls.push({ trait, type, own });
      continue;
    } else if (name) {
      if (node.type === "function_item") item({ kind: "fn", ...parameters(node, crate), generated: attributes(node).some((attribute) => !/^#\[(cfg|allow|must_use|inline|doc|expect|cold|track_caller|test|no_mangle|unsafe|export_name)/.test(attribute)) });
      else if (node.type === "struct_item") {
        const fields = fieldsOf(node.childForFieldName("body"), crate);
        item({ kind: "struct", fields });
        if (fields) add(structs, name, fields);
      } else if (node.type === "enum_item") {
        const cases = new Map();
        for (const variant of node.childForFieldName("body").namedChildren.filter((child) => child.type === "enum_variant")) {
          const fields = fieldsOf(variant.childForFieldName("body"), crate);
          const label = variant.childForFieldName("name").text;
          cases.set(label, fields);
          if (fields && variant.childForFieldName("body")) add(variants, `${name}::${label}`, fields);
        }
        item({ kind: "enum", cases });
      } else if (node.type === "trait_item") {
        item({ kind: "trait" });
        const own = [];
        for (const inner of node.childForFieldName("body").namedChildren) {
          if (!["function_item", "function_signature_item"].includes(inner.type) || guard(inner, crate).off) continue;
          const entry = { name: inner.childForFieldName("name").text, ...parameters(inner, crate) };
          own.push(entry);
          add(methods, entry.name, entry);
          add(assoc, `${name}::${entry.name}`, entry);
        }
        add(traits, name, own);
      } else item({ kind: node.type });
    }
  }
}

/** 🔎️ Records paths, struct shapes and calls below one item. */
function scan(mod, node, file, test, self, offset = 0, bound = new Set()) {
  const line = () => node.startPosition.row + 1 + offset;
  if (node.type === "use_declaration" && !node.parent?.type.endsWith("_file") && node.parent?.type === "block") {
    const out = [];
    useTree(node.childForFieldName("argument"), [], out);
    for (const use of out) imported({ ...use, mod, file, line: line(), test });
    for (const use of out) bound.add(use.alias);
    return;
  }
  if (node.type === "attribute_item" || node.type.includes("comment") || node.type === "mod_item" || node.type === "use_declaration" || node.type === "macro_definition") return;
  const gate = node.parent && ["block", "declaration_list", "field_initializer_list", "arguments", "match_block"].includes(node.parent.type) ? guard(node, mod.crate) : {};
  if (gate.off) return;
  const under = test || gate.test;
  if (node.type === "function_item" || node.type === "block") bound = new Set(bound);
  if (node.type === "block") for (const child of node.namedChildren) if (["function_item", "struct_item", "enum_item", "const_item", "static_item", "type_item"].includes(child.type)) bound.add(child.childForFieldName("name").text);
  if (node.type === "let_declaration" || node.type === "parameter" || node.type === "closure_parameters" || node.type === "match_pattern" || node.type === "for_expression")
    for (const name of (node.childForFieldName("pattern") ?? node).text.match(/\b[a-z_]\w*\b/g) ?? []) bound.add(name);
  const site = (entry) => judge({ mod, file, line: line(), test: under, self, ...entry });
  if ((node.type === "scoped_identifier" || node.type === "scoped_type_identifier") && !["scoped_identifier", "scoped_type_identifier"].includes(node.parent?.type) && !node.text.startsWith("<")) {
    const path = node.text.replace(/::<[\s\S]*>/, "").replace(/\s/g, "").split("::");
    if (!bound.has(path[0]) && path.every((segment) => /^(r#)?\w*$/.test(segment))) site({ type: "path", path });
  }
  if (node.type === "struct_expression" || node.type === "struct_pattern") {
    const name = node.childForFieldName(node.type === "struct_pattern" ? "type" : "name").text.replace(/::<[\s\S]*?>/g, "").replace(/<[\s\S]*>/, "").replace(/\s/g, "");
    const body = node.type === "struct_pattern" ? real(node).slice(1) : real(node.childForFieldName("body"));
    const live = body.filter((child) => !guard(child, mod.crate).off);
    const given = live.map((child) => (child.childForFieldName("field") ?? child.childForFieldName("name") ?? (child.type === "shorthand_field_initializer" ? child.namedChildren.at(-1) : child.namedChildren.find((inner) => /identifier/.test(inner.type))))?.text).filter((field, index) => field && !["base_field_initializer", "remaining_field_pattern"].includes(live[index].type));
    const rest = live.some((child) => child.type === "base_field_initializer" || child.type === "remaining_field_pattern");
    site({ type: "shape", path: name.split("::"), given, rest, pattern: node.type === "struct_pattern" });
  }
  if (node.type === "call_expression") {
    let callee = node.childForFieldName("function");
    if (callee.type === "generic_function") callee = callee.childForFieldName("function");
    const given = real(node.childForFieldName("arguments")).filter((child) => !guard(child, mod.crate).off).length;
    if (callee.type === "field_expression") site({ type: "method", name: callee.childForFieldName("field").text, given, line: callee.childForFieldName("field").startPosition.row + 1 + offset });
    else if (callee.type === "scoped_identifier" || (callee.type === "identifier" && !bound.has(callee.text))) {
      const path = callee.text.replace(/::<[\s\S]*>/, "").replace(/\s/g, "").split("::");
      if (!bound.has(path[0]) && path.every((segment) => /^(r#)?\w*$/.test(segment))) site({ type: "call", path, given });
    }
  }
  if (node.type === "macro_invocation") {
    const tokens = node.namedChildren.find((child) => child.type === "token_tree");
    if (tokens) expand(mod, node, tokens, file, under, self, offset, bound);
    return;
  }
  if (node.type === "token_tree") return;
  for (const child of node.namedChildren) scan(mod, child, file, under, self, offset, bound);
}

/** 🫥️ Rewrites what the grammar does not know into what it does, keeping every position. */
const BLANKS = [
  [/\basync(\s+move)?(?=\s*\|)/g, (found) => found.replace("async", "     ")],
  [/(\btype\s+\w+[^;{}]*?)(\bwhere\b[^;{}]*)(?=;)/g, (found, head, clause) => head + clause.replace(/[^\n]/g, " ")],
  [/\b\d+\.\.(?=\s*(=>|,|\)))/g, (found) => "_".padEnd(found.length)],
  [/(\|\s*)_(?=\s*=[^>=])/g, "$1q"],
  [/\bunsafe(?=\s+extern\s+"[\w-]+"\s*\{)/g, "      "],
  [/\+\s*\?Sized\b/g, (found) => " ".repeat(found.length)],
  [/(\bconst\s+\w+\s*:\s*\w+)(\s*=\s*\w+)(?=\s*[,>])/g, (found, head, value) => head + " ".repeat(value.length)],
];
const readable = (code) => BLANKS.reduce((text, [from, to]) => text.replace(from, to), code);

/** 🧶️ Reads a macro's tokens as code where they parse as code, else keeps their crate paths. */
function expand(mod, node, tokens, file, test, self, offset, bound) {
  const text = tokens.text.slice(1, -1);
  const row = tokens.startPosition.row + offset;
  const macro = node.childForFieldName("macro").text;
  const tries = [`fn __m() { __f(${text}\n); }`, `fn __m() { ${text}\n}`, `${text}`];
  if (/(^|_)matches$/.test(macro)) {
    let depth = 0;
    const comma = [...text].findIndex((char) => ((depth += "([{".includes(char) ? 1 : ")]}".includes(char) ? -1 : 0), char === "," && !depth));
    if (comma > 0) tries.unshift(`fn __m() { match ${text.slice(0, comma)} { ${text.slice(comma + 1).replace(/,\s*$/, "")} => {} } }`);
  }
  if (/^(quote|quote_spanned|parse_quote|stringify|concat)$/.test(macro.split("::").at(-1))) return;
    for (const code of tries) {
      const tree = parser.parse(readable(code));
      const good = !tree.rootNode.hasError();
      if (good) scan(mod, tree.rootNode, file, test, self, row, new Set(bound));
      tree.delete();
      if (good) return;
    }
  const code = tokens.text.replace(/"(\\.|[^"\\])*"/g, (found) => found.replace(/[^\n]/g, " "));
  for (const match of code.matchAll(/(?<![\w$:.'])(semio_\w+)((?:::\w+)+)/g)) judge({ mod, file, line: tokens.startPosition.row + 1 + offset + code.slice(0, match.index).split("\n").length - 1, test, type: "path", path: [match[1], ...match[2].slice(2).split("::")] });
}

function source(mod, file, dir, test) {
  const parsed = parser.parse(readable(read(file)), undefined, { bufferSize: 1 << 24 });
  const top = parsed.rootNode.namedChildren;
  if (top.some((node) => node.type === "inner_attribute_item" && /^#!\[cfg\(/.test(node.text) && condition(node.text.slice(7, -2), mod.crate.features) === false)) return parsed.delete();
  if (top.some((node) => node.type === "inner_attribute_item" && /^#!\[cfg\(/.test(node.text) && condition(node.text.slice(7, -2), mod.crate.features) === "test")) test = mod.test = true;
  if (parsed.rootNode.hasError()) mod.open = true;
  if (!checking && parsed.rootNode.hasError()) report("0-parse", file, 1, "the parser does not read this file whole");
  walk(mod, top.filter((node) => node.type !== "inner_attribute_item"), file, dir, test);
  parsed.delete();
}

function load(crate) {
  if (crate.root) return crate.root;
  crate.root = module(crate, "crate", null, false);
  if (existsSync(crate.lib)) {
    roots.push({ mod: crate.root, file: crate.lib, dir: dirname(crate.lib), test: false });
    const pass = checking;
    checking = false;
    source(crate.root, crate.lib, dirname(crate.lib), false);
    checking = pass;
  }
  else crate.root.open = true;
  return crate.root;
}
const closure = [...crates.values()].filter((crate) => crate.seen);
if (process.env.CRATE) for (const crate of crates.values()) if (crate.name.includes(process.env.CRATE)) console.error("crate", crate.name, Boolean(crate.seen), [...crates.values()].filter((other) => other.seen && other.edges.some((edge) => edge.path === crate.dir)).map((other) => other.name).join(" "));
for (const crate of closure) {
  load(crate);
  const extra = [];
  const own = manifest(crate.dir);
  const build = join(crate.dir, typeof own.package.build === "string" ? own.package.build : "build.rs");
  if (existsSync(build)) extra.push({ file: build, build: true });
  if (crate.member) for (const target of [...(own.test ?? []).map((test) => test.path ?? `tests/${test.name}.rs`), ...(own.bin ?? []).map((bin) => bin.path).filter(Boolean), ...(own.example ?? []).map((example) => example.path).filter(Boolean)]) extra.push({ file: resolve(crate.dir, target), build: false });
  for (const { file, build } of extra) {
    if (!existsSync(file)) continue;
    const target = { ...crate, ident: "__target", buildScript: build, origin: crate, test: !build };
    target.root = module(target, "crate", null, !build);
    roots.push({ mod: target.root, file, dir: dirname(file), test: !build });
    source(target.root, file, dirname(file), !build);
  }
}

const unbuilt = (site) => (site.test || site.mod.test) && !(site.mod.crate.origin ?? site.mod.crate).member;
const UNKNOWN = { unknown: true };
function external(crate, name, test) {
  const origin = crate.origin ?? crate;
  if (name === crate.ident || (crate.origin && !crate.buildScript && name === origin.ident)) return load(origin);
  for (const edge of origin.edges) {
    if (!applies(edge) || !enabled(origin, edge)) continue;
    if (crate.buildScript ? edge.kind !== "build-dependencies" : edge.kind === "build-dependencies" || (edge.kind === "dev-dependencies" && !test)) continue;
    const library = edge.path ? crateAt(edge.path) : null;
    if (edge.key === name && library && !edge.renamed) {
      if (library.ident === name) return load(library);
    } else if (edge.key === name) return library ? load(library) : UNKNOWN;
    else if (library && library.ident === name && !edge.renamed) return load(library);
  }
}

function member(mod, name, from, seen) {
  const key = !from || from === mod.crate ? name : `-${name}`;
  const cached = (mod.cache ??= new Map()).get(key);
  if (cached) return cached;
  const top = !seen.size;
  const result = search(mod, name, from, seen);
  if (checking && (result.items || top)) mod.cache.set(key, result);
  return result;
}

function search(mod, name, from, seen) {
  const own = (mod.items.get(name) ?? []).filter((item) => !from || from === mod.crate || (item.public && !item.only));
  const found = [];
  let unknown = mod.open;
  for (const item of own) {
    if (item.kind !== "use") found.push(item);
    else if (!seen.has(item.use)) {
      seen.add(item.use);
      const target = follow(item.use.mod, item.use.path, item.use.test, seen);
      seen.delete(item.use);
      if (target.items) found.push(...target.items);
      else if (target.unknown) unknown = true;
      else found.push({ kind: "broken" });
    }
  }
  if (found.length) return { items: found };
  for (const glob of mod.globs) {
    const stamp = `${glob.file}:${glob.line}:${glob.path.join("::")}:${name}`;
    if ((from && !glob.public && from !== mod.crate) || seen.has(stamp)) continue;
    seen.add(stamp);
    const target = follow(glob.mod, glob.path, glob.test, seen);
    const inner = target.items?.[0];
    if (inner?.kind === "mod") {
      const next = member(inner.module, name, mod.crate === inner.module.crate ? null : mod.crate, seen);
      if (next.items) found.push(...next.items);
      else unknown ||= next.unknown;
    } else if (inner?.kind === "enum") {
      if (inner.cases.has(name)) found.push({ kind: "variant", fields: inner.cases.get(name) });
    } else unknown = true;
  }
  return found.length ? { items: found } : { unknown, private: !mod.open && (mod.items.get(name) ?? []).length > 0 };
}

const BUILTIN = new Set(["std", "core", "alloc", "proc_macro", "Self", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "bool", "char", "str"]);
function follow(mod, path, test, seen = new Set()) {
  if (seen.size > 40) return UNKNOWN;
  let index = 0;
  let current = mod;
  const [first] = path;
  if (first === "crate" || first === "$crate") [current, index] = [mod.crate.root ?? load(mod.crate), 1];
  else if (first === "self") index = 1;
  else if (first === "super") while (path[index] === "super" && current) [current, index] = [current.parent, index + 1];
  else if (first === "" || !mod.items.get(first)?.some((item) => !(item.kind === "use" && item.use.path.length === 1 && item.use.path[0] === first))) {
    if (first === "") index = 1;
    const root = external(mod.crate, path[index], test || mod.test);
    if (root === UNKNOWN) return UNKNOWN;
    if (root) [current, index] = [root, index + 1];
    else if (BUILTIN.has(first)) return UNKNOWN;
    else {
      const glob = member(mod, first, null, seen);
      if (!glob.items) return glob.unknown && !/^semio_/.test(first) ? UNKNOWN : { failed: first, at: 0 };
    }
  }
  if (!current) return UNKNOWN;
  if (index === path.length) return { items: [{ kind: "mod", module: current }] };
  for (; index < path.length; index++) {
    const name = path[index];
    const found = member(current, name, current.crate === mod.crate ? null : mod.crate, seen);
    if (!found.items) return found.unknown ? UNKNOWN : { failed: name, at: index, where: current, private: found.private };
    if (index === path.length - 1) return { items: found.items };
    const next = found.items.find((item) => item.kind === "mod" && member(item.module, path[index + 1], null, new Set(seen)).items) ?? found.items.find((item) => item.kind === "mod") ?? found.items.find((item) => item.kind !== "fn") ?? found.items[0];
    if (next.kind === "mod") current = next.module;
    else if (next.kind === "enum" && next.cases.has(path[index + 1]) && index + 2 === path.length) return { items: [{ kind: "variant", fields: next.cases.get(path[index + 1]) }] };
    else return { unknown: true, type: next.kind, rest: path.slice(index) };
  }
}

const where = (result) => (result.where ? ` in ${result.where.crate.ident}::${result.where.name}` : "");
const gated = (result, name) => (result.where?.gated.has(name) ? ` (only with cfg(${result.where.gated.get(name)}))` : "");
function missing(site, path, result) {
  const origin = site.mod.crate.origin ?? site.mod.crate;
  const head = path[0] === "" ? path[1] : path[0];
  if (result.at === 0 || (result.at === 1 && path[0] === "")) {
    if (!/^semio_/.test(head)) return;
    const edge = origin.edges.find((entry) => entry.key === head);
    return report("1-crate", site.file, site.line, `${head} is not a ${site.mod.crate.buildScript ? "build" : site.test || site.mod.test ? "dev or normal" : "normal"} dependency of ${origin.name}${edge ? ` (declared as ${edge.kind}${edge.optional ? ", optional" : ""})` : ""}`);
  }
  if (result.failed === undefined) return;
  if (result.failed.startsWith("__")) return;
  report("3-name", site.file, site.line, `${path.join("::")}: no ${result.private ? "public " : ""}${result.failed}${where(result)}${gated(result, result.failed)} [${origin.name}]`);
}
function imported(use) {
  if (!use.path.length || !use.path.at(-1) || unbuilt(use)) return;
  const result = follow(use.mod, use.path, use.test, new Set([use]));
  if (!result.items && !result.unknown) missing(use, use.path, result);
}
const shapes = (site) => {
  const { path } = site;
  if (path.length === 1 && path[0] === "Self") return site.self ? structs.get(site.self) : undefined;
  if (path[0] === "Self") return site.self ? variants.get(`${site.self}::${path[1]}`) : undefined;
  const result = follow(site.mod, path, site.test);
  const found = result.items?.filter((item) => item.kind === "struct" || item.kind === "variant");
  if (found?.length) return found.every((item) => item.fields) ? found.map((item) => item.fields) : undefined;
  if (result.items?.length) return undefined;
  const [owner, name] = [path.at(-2), path.at(-1)];
  return owner && /^[A-Z]/.test(owner) ? variants.get(`${owner}::${name}`) : structs.get(name);
};
const AUDITED = readFileSync(join(import.meta.dirname, "rustB-audit.mjs"), "utf8").match(/const STD_METHODS = new Set\("([^"]*)"/)[1].split(" ");
const STD = new Set([...AUDITED, "splice", "align", "midpoint", "column", "combine", "mode", "file", "delimiter", "new", "default", "from", "into", "clone", "len", "get", "insert", "push", "iter", "map", "next", "fmt", "eq", "cmp", "hash", "drop", "as_ref", "as_str", "to_string", "write", "read", "join", "split", "contains", "extend", "remove", "take", "replace", "find", "filter", "count", "last", "min", "max", "add", "sub", "mul", "div", "abs", "lock", "send", "recv", "flush", "wait", "set", "with", "is_empty", "from_str", "parse", "try_from", "try_into", "collect", "apply", "call", "finish", "build", "clear", "get_mut", "entry", "keys", "values", "sum", "any", "all", "zip", "chain", "rev", "sort", "fold", "position", "map_err", "ok", "err", "and_then", "open", "create", "close", "start", "end", "resolve", "load", "store", "swap", "merge", "seek", "update", "serialize", "deserialize", "poll", "abort", "spawn", "exp", "ln", "powf", "powi", "sqrt", "floor", "ceil", "round", "trim", "first", "skip", "step_by", "windows", "chunks", "concat", "repeat", "starts_with", "ends_with", "display", "arg", "args", "env", "status", "output", "kill", "id", "name", "kind", "path", "index"]);
function judge(site) {
  sites++;
  if (unbuilt(site)) return;
  if (site.type === "path") {
    const result = follow(site.mod, site.path, site.test);
    if (!result.items && !result.unknown && !(site.path[0].match(/^[A-Z]/))) missing(site, site.path, result);
  } else if (site.type === "shape") {
    if (inMacros.has(site.path.at(-1))) return;
    const found = shapes(site);
    if (!found?.length) return;
    const fits = found.some((fields) => site.given.every((given) => fields.some((field) => field.name === given)) && (site.rest || fields.every((field) => field.optional || site.given.includes(field.name))));
    if (fits) return;
    const [fields] = found;
    const lacking = fields.filter((field) => !field.optional && !site.given.includes(field.name)).map((field) => field.name);
    const stray = site.given.filter((given) => !fields.some((field) => field.name === given));
    if (stray.length && stray.length >= site.given.length - stray.length) return;
    report("2-fields", site.file, site.line, `${site.pattern ? "pattern" : "literal"} ${site.path.join("::")}: ${site.rest ? "" : lacking.length ? `misses ${lacking.join(", ")}` : ""}${stray.length ? ` has no ${stray.join(", ")}` : ""}${found.length > 1 ? ` (${found.length} types of that name)` : ""} [${(site.mod.crate.origin ?? site.mod.crate).name}]`);
  } else if (site.type !== "path" && inMacros.has(site.type === "method" ? site.name : site.path.at(-1))) {
  } else if (site.type === "method") {
    const known = (methods.get(site.name) ?? []).filter((item) => item.self);
    if (known.length && !STD.has(site.name) && known.every((item) => item.count !== site.given)) report("4-arity", site.file, site.line, `.${site.name}( takes ${[...new Set(known.map((item) => item.count))].join("|")}, given ${site.given}`);
  } else {
    const { path, given } = site;
    const result = follow(site.mod, path, site.test);
    const found = result.items?.filter((item) => item.kind === "fn");
    const fits = (item) => item.count + (item.self ? 1 : 0) === given;
    if (found?.length) {
      if (found.every((item) => !item.generated && !fits(item))) report("4-arity", site.file, site.line, `${path.join("::")} takes ${found[0].count + (found[0].self ? 1 : 0)}, given ${given}`);
    } else if (!result.items && path.length > 1 && (path[0] === "Self" ? path.length === 2 : result.type && result.rest.length === 2)) {
      const owner = path[0] === "Self" ? site.self : path.at(-2);
      const known = assoc.get(`${owner}::${path.at(-1)}`);
      if (known && !known.some(fits) && !(STD.has(path.at(-1)) && !/^[A-Z]/.test(owner ?? ""))) report("4-arity", site.file, site.line, `${path.join("::")} takes ${[...new Set(known.map((item) => item.count + (item.self ? 1 : 0)))].join("|")}, given ${given}`);
    }
  }
}
for (const name of (process.env.DEFS ?? "").split(" ").filter(Boolean)) console.error(name, (methods.get(name) ?? []).map((item) => `${item.self}/${item.count} ${short(item.file ?? "trait")}:${item.line}`).join("; "));
checking = true;
for (const use of uses) imported(use);
for (const root of roots) source(root.mod, root.file, root.dir, root.test);
for (const { trait, own } of impls) {
  const known = traits.get(trait);
  if (!known) continue;
  for (const entry of own) {
    const declared = traits.get(trait).flatMap((list) => list.filter((item) => item.name === entry.name));
    if (declared.length && declared.every((item) => item.count !== entry.count)) report("4-impl", entry.file, entry.line, `${trait}::${entry.name} takes ${declared[0].count}, impl has ${entry.count}`);
  }
}
console.log([...findings.keys()].sort().join("\n"));
console.error(`read ${closure.length} crates of ${members.length} members, ${uses.length} imports, ${sites} sites, ${findings.size} findings, peak ${Math.round(process.resourceUsage().maxRSS / 1024)} MB`);
