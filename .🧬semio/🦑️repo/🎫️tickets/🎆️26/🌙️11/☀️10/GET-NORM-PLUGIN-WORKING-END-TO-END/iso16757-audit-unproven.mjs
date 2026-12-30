// 🔎️ Finds compile faults in norm crates by reading only: missing module files, unresolved paths, undeclared crates, trait impl, arity and field mismatches.
// usage: node iso16757-audit-unproven.mjs <norm>...   (also lists names of own crates that a glob or macro hides)   (shared sources from ~/norm-frozen, norm artifacts from the live tree)
// RUSTB_SHARED=live reads shared sources live; RUSTB_OVERLAY=<folder> prefers its files, a rehearsed patch copy.
import { createRequire } from "node:module";
import { readFileSync, existsSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { homedir } from "node:os";

const LIVE = resolve(import.meta.dirname, "../../../../../../..");
const FROZEN = join(homedir(), "norm-frozen");
const PLUGIN = "✏️s/🔌️plugins/📕️norm";
const ARTIFACTS = `${PLUGIN}/🗿️artifacts/`;
const require = createRequire(join(LIVE, "package.json"));
const Parser = require("web-tree-sitter");
const { parse: toml } = require("smol-toml");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));

const OVERLAY = process.env.RUSTB_OVERLAY;
const SHARED = process.env.RUSTB_SHARED === "live" ? LIVE : FROZEN;
const placed = (path) => {
  if (!path.startsWith(FROZEN + "/")) return path;
  const rest = path.slice(FROZEN.length + 1);
  if (OVERLAY && existsSync(join(OVERLAY, rest))) return join(OVERLAY, rest);
  return join(rest.startsWith(ARTIFACTS) ? LIVE : SHARED, rest);
};
const exists = (path) => existsSync(placed(path));
const read = (path) => readFileSync(placed(path), "utf8");
const short = (path) => path.replace(FROZEN + "/", "").replace(ARTIFACTS, "").replace(PLUGIN, "norm:");

const workspace = toml(read(join(FROZEN, PLUGIN, "Cargo.toml")));
const crates = new Map();

function crateAt(dir) {
  if (crates.has(dir)) return crates.get(dir);
  const manifest = toml(read(join(dir, "Cargo.toml")));
  const crate = { dir, name: manifest.package?.name, deps: new Map(), devDeps: new Map() };
  crates.set(dir, crate);
  const lib = manifest.lib?.path ?? "src/lib.rs";
  crate.lib = resolve(dir, lib);
  crate.macros = manifest.lib?.["proc-macro"] === true;
  crate.ident = (manifest.lib?.name ?? crate.name).replaceAll("-", "_");
  let base = dir;
  while (!existsSync(join(base, "Cargo.toml")) || !/^\[workspace/m.test(read(join(base, "Cargo.toml")))) {
    if (base === dirname(base)) break;
    base = dirname(base);
  }
  const own = manifest.package?.workspace ? resolve(dir, manifest.package.workspace) : base;
  const shared = own === join(FROZEN, PLUGIN) ? workspace : toml(read(join(own, "Cargo.toml")));
  const collect = (table, into) => {
    for (const [key, value] of Object.entries(table ?? {})) {
      let spec = value;
      let root = dir;
      if (spec?.workspace) [spec, root] = [shared.workspace?.dependencies?.[key], own];
      const path = spec?.path ? resolve(root, spec.path) : null;
      into.set(key.replaceAll("-", "_"), path && exists(join(path, "Cargo.toml")) ? path : null);
    }
  };
  const targets = [manifest, ...Object.values(manifest.target ?? {})];
  for (const table of targets) {
    collect(table.dependencies, crate.deps);
    collect(table["build-dependencies"], crate.deps);
    collect(table["dev-dependencies"], crate.devDeps);
  }
  crate.tests = [...(manifest.test ?? [])].map((test) => resolve(dir, test.path ?? `tests/${test.name}.rs`));
  return crate;
}

const faults = new Map();
const fault = (file, line, message) => faults.set(`${short(file)}:${line} ${message}`, file);
const functions = new Map();
const associated = new Map();
const add = (map, key, value) => (map.get(key) ?? map.set(key, []).get(key)).push(value);
const trees = new Map();
const parse = (file) => {
  if (!trees.has(file)) {
    const text = read(file);
    trees.set(file, parser.parse((index) => text.slice(index, index + 16384)));
  }
  return trees.get(file);
};

function module(crate, name, parent, test) {
  return { crate, name, parent, test: test || parent?.test || false, items: new Map(), uses: [], globs: [], open: false };
}

function attributesOf(node) {
  const attributes = [];
  for (let sibling = node.previousNamedSibling; sibling && ["attribute_item", "line_comment", "block_comment"].includes(sibling.type); sibling = sibling.previousNamedSibling)
    if (sibling.type === "attribute_item") attributes.push(sibling.text);
  return attributes;
}

function pathsOfUse(node, prefix, out) {
  if (!node) return;
  if (node.type === "scoped_use_list") {
    const path = node.childForFieldName("path");
    pathsOfUse(node.childForFieldName("list"), [...prefix, ...(path ? path.text.split("::") : [])], out);
  } else if (node.type === "use_list") for (const child of node.namedChildren) pathsOfUse(child, prefix, out);
  else if (node.type === "use_as_clause") {
    const path = [...prefix, ...node.childForFieldName("path").text.split("::")];
    out.push({ path, alias: node.childForFieldName("alias").text, line: node.startPosition.row + 1 });
  } else if (node.type === "use_wildcard") out.push({ path: [...prefix, ...(node.namedChildren[0]?.text.split("::") ?? [])], glob: true, line: node.startPosition.row + 1 });
  else if (node.type === "self" && prefix.length) out.push({ path: prefix, alias: prefix.at(-1), line: node.startPosition.row + 1 });
  else if (!node.type.includes("comment")) {
    const path = [...prefix, ...node.text.split("::")];
    out.push({ path, alias: path.at(-1), line: node.startPosition.row + 1 });
  }
}

const parameters = (node) => {
  const list = node.childForFieldName("parameters");
  const all = list.namedChildren.filter((child) => child.type === "parameter" || child.type === "self_parameter");
  return { count: all.filter((child) => child.type === "parameter" && child.childForFieldName("pattern")?.text !== "self").length, self: all.some((child) => child.type === "self_parameter" || child.childForFieldName("pattern")?.text === "self") };
};

const owner = (type) => type?.text.replace(/<.*$/s, "").split("::").at(-1);

function declare(mod, node, file, base) {
  const name = node.childForFieldName("name")?.text;
  const attributes = attributesOf(node);
  const put = (item) => add(mod.items, name, { ...item, node, file, mod });
  if (node.type === "function_item" || node.type === "function_signature_item") {
    const item = { kind: "fn", ...parameters(node), attributed: attributes.some((attribute) => !/#\[(cfg|doc|allow|must_use|inline|test|expect|deny|track_caller)/.test(attribute)) };
    put(item);
    add(functions, name, item);
  } else if (node.type === "mod_item") {
    const test = attributes.some((attribute) => /cfg\((all\()?test\b/.test(attribute));
    const child = module(mod.crate, name, mod, test);
    put({ kind: "mod", module: child });
    const pathAttribute = attributes.map((attribute) => attribute.match(/^#\[path\s*=\s*"(.*)"\]$/s)?.[1]).find(Boolean);
    const body = node.childForFieldName("body");
    if (body) walk(child, body, file, join(base, pathAttribute ?? name));
    else {
      const flat = dirname(file);
      const candidates = pathAttribute ? [join(base, pathAttribute), join(flat, pathAttribute)] : [join(base, `${name}.rs`), join(base, name, "mod.rs")];
      const found = candidates.find(exists);
      if (found) walk(child, parse(found).rootNode, found, pathAttribute || found.endsWith("mod.rs") ? dirname(found) : join(dirname(found), name));
      else {
        child.open = true;
        fault(file, node.startPosition.row + 1, `module file missing for mod ${name}${pathAttribute ? ` (${pathAttribute})` : ""}`);
      }
    }
  } else if (["struct_item", "enum_item", "union_item"].includes(node.type)) {
    const body = node.childForFieldName("body");
    if (node.type === "enum_item") put({ kind: "enum", variants: new Set(body.namedChildren.filter((child) => child.type === "enum_variant").map((child) => child.childForFieldName("name").text)) });
    else put({ kind: "struct", fields: body?.type === "field_declaration_list" ? body.namedChildren.filter((child) => child.type === "field_declaration").map((child) => ({ name: child.childForFieldName("name").text, optional: attributesOf(child).some((attribute) => attribute.startsWith("#[cfg")) })) : null, attributed: attributes.some((attribute) => !/#\[(cfg|doc|allow|derive|serde|non_exhaustive|repr|must_use|expect|value|schema|artifact|state|dsl|pack)/.test(attribute)) });
  } else if (node.type === "trait_item") {
    const members = [];
    for (const child of node.childForFieldName("body").namedChildren) {
      const member = child.childForFieldName("name")?.text;
      if (child.type === "function_item" || child.type === "function_signature_item") {
        members.push({ name: member, required: child.type === "function_signature_item", ...parameters(child) });
        add(functions, member, { kind: "fn", ...parameters(child) });
        add(associated, name, member);
      } else if (child.type === "associated_type") members.push({ name: member, required: !child.childForFieldName("default_type"), type: true });
      else if (child.type === "const_item") members.push({ name: member, required: !child.childForFieldName("value"), type: true });
    }
    put({ kind: "trait", members, open: node.childForFieldName("body").namedChildren.some((child) => child.type === "macro_invocation") });
  } else if (["type_item", "const_item", "static_item"].includes(node.type)) put({ kind: node.type.split("_")[0] });
  else if (node.type === "macro_definition") {
    put({ kind: "macro" });
    let root = mod;
    while (root.parent) root = root.parent;
    add(root.items, name, { kind: "macro" });
  }
}

function walk(mod, body, file, base) {
  (mod.sources ??= []).push({ nodes: body.namedChildren, file });
  if (body.namedChildren.some((node) => node.type === "inner_attribute_item" && /cfg\((all\()?test\b/.test(node.text))) mod.test = true;
  for (const node of body.namedChildren) {
    if (node.type === "use_declaration") {
      const out = [];
      pathsOfUse(node.childForFieldName("argument"), [], out);
      const exported = node.namedChildren.some((child) => child.type === "visibility_modifier");
      const test = attributesOf(node).some((attribute) => /cfg\((all\()?test\b/.test(attribute));
      for (const use of out) (use.glob ? mod.globs : mod.uses).push({ ...use, file, exported, test: test || mod.test });
    } else if (node.type === "impl_item") {
      const type = owner(node.childForFieldName("type"));
      for (const child of node.childForFieldName("body")?.namedChildren ?? []) {
        const name = child.childForFieldName("name")?.text;
        if (child.type === "function_item") add(functions, name, { kind: "fn", ...parameters(child) });
        if (name) add(associated, type, name);
        if (child.type === "macro_invocation") add(associated, type, "*");
      }
    } else if (node.type === "expression_statement" && node.namedChildren[0]?.type === "macro_invocation") invocation(mod, node.namedChildren[0], file, base);
    else if (node.type === "macro_invocation") invocation(mod, node, file, base);
    else if (node.type === "extern_crate_declaration") {
      const alias = node.childForFieldName("alias")?.text;
      const name = node.childForFieldName("name").text;
      if (alias) {
        (mod.crate.aliases ??= new Map()).set(alias, name);
        mod.uses.push({ path: [name], alias, file, line: node.startPosition.row + 1, exported: true, test: mod.test });
      }
    } else if (node.type === "foreign_mod_item") mod.open = true;
    else declare(mod, node, file, base);
  }
}

function invocation(mod, node, file, base) {
  const include = node.text.match(/^include!\s*\(\s*"(.*)"\s*\)$/s);
  if (include) {
    const found = join(dirname(file), include[1]);
    if (exists(found)) walk(mod, parse(found).rootNode, found, dirname(found));
    else fault(file, node.startPosition.row + 1, `include file missing ${include[1]}`);
  } else mod.open = true;
}

function load(crate) {
  if (crate.root) return crate.root;
  crate.root = module(crate, "crate", null, false);
  if (exists(crate.lib)) walk(crate.root, parse(crate.lib).rootNode, crate.lib, dirname(crate.lib));
  else crate.root.open = true;
  if (crate.macros) crate.root.open = true;
  return crate.root;
}

const UNKNOWN = { kind: "unknown" };
const PRELUDE = new Set(["drop", "std", "core", "alloc", "Self", "self", "Vec", "String", "Option", "Result", "Box", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "bool", "char", "str", "Default", "Clone", "Iterator", "ToString", "From", "Into", "Ord", "PartialEq", "Eq", "Some", "None", "Ok", "Err", "Drop", "Send", "Sync", "Copy", "Sized", "AsRef", "ToOwned", "IntoIterator", "Extend", "FromIterator", "PartialOrd", "Fn", "FnMut", "FnOnce", "TryFrom", "TryInto", "DoubleEndedIterator", "ExactSizeIterator", "Unpin", "AsMut"]);

function externRoot(crate, name, test) {
  if (crate.aliases?.has(name)) return crate.aliases.get(name) === "self" ? load(crate) : externRoot(crate, crate.aliases.get(name), test);
  if (name === crate.ident) return load(crate);
  const dir = crate.deps.has(name) ? crate.deps.get(name) : test ? crate.devDeps.get(name) : undefined;
  if (dir === undefined) return undefined;
  return dir === null ? UNKNOWN : load(crateAt(dir));
}

function member(mod, name, seen) {
  const cached = (mod.cache ??= new Map()).get(name);
  if (cached) return { items: cached };
  const result = search(mod, name, seen);
  if (result.items) mod.cache.set(name, result.items);
  return result;
}

function search(mod, name, seen) {
  const key = `${name}`;
  const own = mod.items.get(key);
  if (own) return { items: own };
  const found = [];
  let unknown = mod.open;
  for (const use of mod.uses) {
    if (use.alias !== name || use.seeking) continue;
    use.seeking = true;
    const target = follow(mod, use.path, use.test, seen);
    use.seeking = false;
    if (target.items) found.push(...target.items);
    else if (target.module) found.push({ kind: "mod", module: target.module });
    else unknown = true;
  }
  if (found.length) return { items: found };
  for (const glob of mod.globs) {
    const stamp = `${glob.file}:${glob.line}:${glob.path.join("::")}:${name}`;
    if (seen.has(stamp)) continue;
    seen.add(stamp);
    const target = follow(mod, glob.path, glob.test, seen);
    if (target.module) {
      const inner = member(target.module, name, seen);
      if (inner.items) found.push(...inner.items);
      else if (inner.unknown) unknown = true;
    } else if (target.items?.[0]?.kind === "enum") {
      if (target.items[0].variants.has(name)) found.push({ kind: "variant" });
    } else unknown = true;
  }
  return found.length ? { items: found } : { unknown };
}

function follow(mod, path, test, seen = new Set()) {
  if (path.length > 1 && path.at(-1) === "self") path = path.slice(0, -1);
  if (seen.size > 60) return { unknown: true };
  let index = 0;
  let current = mod;
  const [first] = path;
  if (first === "crate" || first === "$crate") [current, index] = [load(mod.crate), 1];
  else if (first === "self") index = 1;
  else if (first === "super") while (path[index] === "super" && current) [current, index] = [current.parent, index + 1];
  else if (first === "" || !(mod.items.has(first) || mod.uses.some((use) => use.alias === first && !use.seeking && !(use.path.length === 1 && use.path[0] === first)))) {
    if (first === "") index = 1;
    const root = externRoot(mod.crate, path[index], test || mod.test);
    if (root === UNKNOWN) return { unknown: true };
    if (root) [current, index] = [root, index + 1];
    else if (PRELUDE.has(first)) return { unknown: true };
    else {
      const inGlob = member(mod, first, seen);
      if (!inGlob.items) return inGlob.unknown ? { unknown: true } : { failed: first, at: 0 };
    }
  }
  if (!current) return { unknown: true };
  if (index === path.length) return { module: current };
  for (; index < path.length; index++) {
    const name = path[index];
    const found = member(current, name, seen);
    if (!found.items) return found.unknown ? { unknown: true } : { failed: name, at: index, where: current };
    const last = index === path.length - 1;
    if (last) return found.items[0].kind === "mod" ? { module: found.items[0].module, items: found.items } : { items: found.items };
    const next = found.items.find((item) => item.kind === "mod") ?? found.items[0];
    if (next.kind === "mod") current = next.module;
    else {
      const rest = path[index + 1];
      if (next.kind === "enum" && next.variants.has(rest)) return { items: [{ kind: "variant" }] };
      if (["enum", "struct", "trait"].includes(next.kind)) {
        const known = associated.get(name) ?? [];
        if (known.includes(rest) || known.includes("*") || functions.has(rest)) return { unknown: true };
        return { failed: rest, at: index + 1, soft: true };
      }
      return { unknown: true };
    }
  }
  return { module: current };
}

const STD_METHODS = new Set("len is_empty iter iter_mut into_iter map filter filter_map find find_map any all count collect cloned copied clone to_string to_owned into as_str as_ref as_mut unwrap unwrap_or unwrap_or_else unwrap_or_default expect expect_err unwrap_err ok err ok_or ok_or_else and_then or_else is_some is_none is_ok is_err is_some_and is_none_or push push_str pop insert remove get get_mut first last contains contains_key starts_with ends_with split split_once trim join concat extend retain sort sort_by sort_by_key dedup reverse rev enumerate zip chain skip take step_by fold sum product min max min_by max_by min_by_key max_by_key position rposition flat_map flatten nth next peekable chunks windows keys values values_mut entry or_insert or_insert_with or_default lines chars bytes char_indices format parse replace to_lowercase to_uppercase abs sqrt powi powf floor ceil round max clamp is_finite to_bits from_bits total_cmp partial_cmp cmp eq ne lt le gt ge hash fmt write_str write_fmt as_slice as_bytes as_array as_object as_f64 as_u64 as_i64 as_bool is_null is_string is_array is_object pointer saturating_sub saturating_add saturating_mul checked_add checked_sub checked_mul checked_div wrapping_add div_ceil rem_euclid is_multiple_of try_into try_from to_vec into_boxed_slice borrow borrow_mut lock read write send recv spawn kind to_path_buf display exists is_dir is_file extension file_name file_stem parent with_extension strip_prefix strip_suffix read_dir path metadata canonicalize components take_while skip_while map_while scan inspect cycle last_mut split_at split_off drain truncate resize clear reserve capacity append binary_search binary_search_by_key sort_unstable sort_unstable_by sort_unstable_by_key is_subset is_superset is_disjoint difference union intersection symmetric_difference trim_start trim_end trim_start_matches trim_end_matches split_whitespace rsplit rsplit_once splitn matches match_indices find_char rfind char_len is_ascii_digit is_ascii_alphanumeric is_ascii_lowercase is_ascii_uppercase is_alphanumeric is_alphabetic is_numeric is_whitespace is_uppercase is_lowercase to_ascii_lowercase to_ascii_uppercase eq_ignore_ascii_case encode_utf8 len_utf8 as_deref as_deref_mut transpose zip_with xor and or not then then_some filter_entry from_fn min_element ln log10 log2 exp sin cos tan atan atan2 asin acos hypot signum mul_add recip to_radians to_degrees trunc fract is_sign_negative is_nan rem add sub mul div neg try_fold reduce unzip partition max_element contains_point iter_names leak as_ptr into_keys into_values first_key_value last_key_value range get_or_insert_with replace_range char_count unwrap_unchecked into_inner elapsed as_millis as_secs is_char_boundary repeat escape_default is_sorted chunks_exact concat_idents abs_diff pow checked_pow count_ones leading_zeros type_name is_positive is_negative flush read_to_string write_all map_or map_or_else to_string_lossy wait_with_output stdout stdin stderr get_or_init sin_cos extend_from_slice as_secs_f64 arg args output status success try_reserve_exact try_reserve is_gt is_le is_lt is_ge command_id pointer_mut is_u64 env is_infinite is_ascii_hexdigit is_ascii split_last split_first to_be_bytes to_le_bytes from_le_bytes clone_from write_char then_with trim_matches debug_struct finish_non_exhaustive finish field is_ok_and next_power_of_two split_ascii_whitespace dedup_by cosh as_os_str ancestors copy_from_slice __dsl_to_record_controlled get_or_insert each_ref next_down binary_search_by fetch_add load store to_str replacen is_eq exp_m1 ln_1p unsigned_abs try_for_each is_control cbrt copysign by_ref next_up sinh tanh front_mut back_mut back".split(" "));

function check(crate, mod, node, file, test) {
  const line = () => node.startPosition.row + 1;
  const under = test || /cfg\((all\()?test\b/.test(attributesOf(node).join());
  if (node.type === "macro_definition" || node.type === "attribute_item" || node.type === "use_declaration") return;
  if (node.type === "mod_item") return;
  const generic = (name) => {
    for (let scope = node; scope; scope = scope.parent)
      if (scope.childForFieldName("type_parameters")?.text.match(new RegExp(`\\b${name}\\b`))) return true;
    return false;
  };
  const local = (name) => {
    for (let scope = node.parent; scope; scope = scope.parent)
      if (scope.type === "block" && scope.namedChildren.some((child) => child.childForFieldName("name")?.text === name || (child.type === "use_declaration" && new RegExp(`\\b${name}\\b|\\*`).test(child.text)))) return true;
    return false;
  };
  const resolvePath = (text) => {
    const path = text.replace(/::<.*>/s, "").replace(/\s/g, "").split("::");
    if (generic(path[0]) || local(path[0]) || path[0].startsWith("<")) return { unknown: true };
    return follow(mod, path, under);
  };
  const report = (text, result) => {
    unproven(text.replace(/::<.*>/s, "").replace(/\s/g, "").split("::"), result, file, line(), crate);
    if (result.failed === undefined || result.failed.startsWith("__")) return;
    if (/^[a-z]\w*(_\w+)+$/.test(result.failed) && result.at === 0 && !externRoot(crate, result.failed, true) && [...crates.values()].some((other) => other.ident === result.failed)) fault(file, line(), `crate ${result.failed} is not a dependency of ${crate.name}`);
    else fault(file, line(), `unresolved ${text.replace(/\s+/g, "")} (no ${result.failed}${result.where ? ` in ${result.where.crate.ident}::${result.where.name}` : ""}) [${crate.name}]`);
  };
  if ((node.type === "scoped_identifier" || node.type === "scoped_type_identifier") && node.parent.type !== "scoped_identifier" && node.parent.type !== "scoped_type_identifier" && !node.text.startsWith("<")) report(node.text, resolvePath(node.text));
  if (node.type === "call_expression") {
    const callee = node.childForFieldName("function");
    const given = node.childForFieldName("arguments").namedChildren.filter((child) => !child.type.includes("comment") && child.type !== "attribute_item").length;
    if (callee.type === "field_expression") {
      const name = callee.childForFieldName("field").text;
      const known = (functions.get(name) ?? []).filter((item) => item.self);
      if (!known.length && !STD_METHODS.has(name)) fault(file, callee.childForFieldName("field").startPosition.row + 1, `method .${name}( is defined nowhere [${crate.name}]`);
      else if (known.length && !STD_METHODS.has(name) && known.every((item) => item.count !== given)) fault(file, callee.childForFieldName("field").startPosition.row + 1, `method .${name}( takes ${[...new Set(known.map((item) => item.count))].join("/")} arguments, given ${given}`);
    } else if (callee.type === "identifier" || callee.type === "scoped_identifier") {
      let bound = false;
      for (let scope = node.parent; scope && callee.type === "identifier" && !bound; scope = scope.parent)
        if (["function_item", "closure_expression", "match_arm", "for_expression", "if_expression", "block", "while_expression"].includes(scope.type)) bound = new RegExp(`(let\\s+(mut\\s+)?|[|(,]\\s*(mut\\s+)?)${callee.text}\\b\\s*[:=|),]`).test(scope.text);
      const result = bound || (callee.type === "identifier" && (local(callee.text) || /^[A-Z]/.test(callee.text))) ? {} : resolvePath(callee.text);
      const found = result.items?.filter((item) => item.kind === "fn");
      if (found?.length && found.every((item) => !item.attributed && item.count + (item.self ? 1 : 0) !== given)) fault(file, line(), `${callee.text} takes ${found[0].count} arguments, given ${given}`);
      if (callee.type === "identifier") report(callee.text, result);
    }
  }
  if (node.type === "struct_expression") {
    const name = node.childForFieldName("name");
    const result = name.text === "Self" ? {} : resolvePath(name.text);
    const struct = result.items?.length === 1 ? result.items[0] : null;
    if (struct?.kind === "struct" && struct.fields && !struct.attributed) {
      const body = node.childForFieldName("body").namedChildren;
      const given = body.map((child) => (child.type === "field_initializer" ? child.childForFieldName("field")?.text ?? child.namedChildren[0]?.text : child.type === "shorthand_field_initializer" ? child.text.split(/\s+/).at(-1) : null)).filter(Boolean);
      const unknown = given.filter((field) => !struct.fields.some((known) => known.name === field));
      const rest = body.some((child) => child.type === "base_field_initializer");
      const missing = rest ? [] : struct.fields.filter((field) => !field.optional && !given.includes(field.name)).map((field) => field.name);
      if (unknown.length) fault(file, line(), `${name.text} has no field ${unknown.join(", ")}`);
      if (missing.length) fault(file, line(), `${name.text} misses field ${missing.join(", ")}`);
    }
  }
  if (node.type === "impl_item" && node.childForFieldName("trait")) {
    const trait = node.childForFieldName("trait").text.replace(/<.*$/s, "");
    const result = resolvePath(trait);
    if (!trait.includes("::")) report(trait, result);
    const found = result.items?.filter((item) => item.kind === "trait");
    if (found?.length === 1 && !found[0].open) {
      const children = node.childForFieldName("body").namedChildren;
      const own = children.filter((child) => child.childForFieldName("name"));
      for (const child of own) {
        const name = child.childForFieldName("name").text;
        const known = found[0].members.find((entry) => entry.name === name);
        if (!known) fault(file, child.startPosition.row + 1, `${name} is not a member of trait ${trait}`);
        else if (!known.type && parameters(child).count !== known.count) fault(file, child.startPosition.row + 1, `${trait}::${name} takes ${known.count} parameters, impl has ${parameters(child).count}`);
      }
      const missing = found[0].members.filter((entry) => entry.required && !own.some((child) => child.childForFieldName("name").text === entry.name));
      if (missing.length && !children.some((child) => child.type === "macro_invocation")) fault(file, line(), `impl ${trait} misses ${missing.map((entry) => entry.name).join(", ")}`);
    }
  }
  if (node.type === "token_tree" && node.parent.type === "macro_invocation") {
    for (const match of node.text.replace(/"(\\.|[^"\\])*"/g, '""').matchAll(/(?<![\w$:.])((?:crate|semio_\w+|super)(?:::\w+)+)/g)) report(match[1], follow(mod, match[1].split("::"), under));
    return;
  }
  for (const child of node.namedChildren) check(crate, mod, child, file, under);
}

function unproven(path, result, file, line, crate) {
  if (!result.unknown || !/^semio_|^crate$/.test(path[0])) return;
  const at = path.findIndex((_, index) => index > 0 && follow(load(crate), path.slice(0, index + 1), true).unknown);
  const parent = at > 0 ? follow(load(crate), path.slice(0, at), true) : {};
  if (parent.module) fault(file, line, `UNPROVEN ${path.slice(0, at + 1).join("::")}`);
}

function checkModules(crate, mod) {
  for (const items of mod.items.values()) for (const item of items) if (item.kind === "mod" && item.mod === mod) checkModules(crate, item.module);
  for (const use of [...mod.uses, ...mod.globs]) {
    const result = follow(mod, use.path, use.test);
    unproven(use.path, result, use.file, use.line, mod.crate);
    if (result.failed !== undefined) fault(use.file, use.line, `use ${use.path.join("::")}${use.glob ? "::*" : ""}: no ${result.failed}${result.where ? ` in ${result.where.crate.ident}::${result.where.name}` : ""} [${crate.name}]`);
  }
}

const norms = process.argv.slice(2);
const members = workspace.workspace.members.map((path) => join(FROZEN, PLUGIN, path)).filter((path) => exists(join(path, "Cargo.toml")));
const audited = new Set(norms.flatMap((norm) => readdirSync(join(LIVE, ARTIFACTS)).filter((folder) => folder.endsWith(norm))));
function find(dir, out) {
  for (const entry of readdirSync(join(LIVE, dir.slice(FROZEN.length + 1)), { withFileTypes: true }))
    if (entry.isDirectory() && entry.name !== "target") find(join(dir, entry.name), out);
    else if (entry.name === "Cargo.toml") out.push(dir);
  return out;
}
const own = [...audited].flatMap((folder) => find(join(FROZEN, ARTIFACTS, folder), [])).filter((dir) => toml(read(join(dir, "Cargo.toml"))).package);
const closure = [...own, ...members];
for (const dir of closure) {
  const crate = crateAt(dir);
  for (const next of [...crate.deps.values(), ...(own.includes(dir) ? crate.devDeps.values() : [])]) if (next && !closure.includes(next)) closure.push(next);
}
for (const dir of closure) load(crateAt(dir));
for (const dir of own) {
  const crate = crateAt(dir);
  const roots = [{ root: load(crate), file: crate.lib, test: false }];
  for (const file of crate.tests.filter(exists)) {
    const root = module({ ...crate, ident: "__test", aliases: new Map(), deps: new Map([...crate.deps, ...crate.devDeps, [crate.ident, crate.dir]]) }, "crate", null, true);
    root.crate.root = root;
    walk(root, parse(file).rootNode, file, dirname(file));
    roots.push({ root, file, test: true });
  }
  for (const { root, test } of roots) {
    checkModules(root.crate, root);
    const visit = (mod) => {
      for (const { nodes, file } of mod.sources ?? []) for (const child of nodes) check(root.crate, mod, child, file, test || mod.test);
      for (const items of mod.items.values()) for (const item of items) if (item.kind === "mod" && item.mod === mod) visit(item.module);
    };
    visit(root);
  }
}
for (const [message, file] of [...faults].sort()) if (norms.some((norm) => file.includes(`${norm}/`))) console.log(message);
console.error(`audited ${own.length} crates, ${closure.length} in closure, ${trees.size} files`);
