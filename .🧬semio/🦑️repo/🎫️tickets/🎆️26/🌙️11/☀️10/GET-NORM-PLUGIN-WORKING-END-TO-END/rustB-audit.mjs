// 🔎️ Finds compile faults in norm crates by reading only: missing module files, unresolved paths, undeclared crates, trait impl, arity and field mismatches.
// usage: node rustB-audit.mjs <norm>...   (shared sources from ~/norm-frozen, norm artifacts from the live tree)
// RUSTB_ENTRY=<manifest path in the tree> audits the dependency closure of that crate (crate names as arguments; RUSTB_LIST=1 lists it), RUSTB_ROOT=<tree> reads everything there, test code excluded.
// RUSTB_TARGET=<triple> judges cfg attributes, target dependencies and feature unification for that target; RUSTB_ENTRY takes several manifests separated by commas.
// RUSTB_SHARED=live reads shared sources live; RUSTB_OVERLAY=<folder> prefers its files, a rehearsed patch copy.
// Results of live norm audits are kept in 🗑️generated/rustB-audit-results/<norm>.txt (with <norm>.json beside it) next to this script, written by every such run and by rustB-audit-watch.mjs.
// A live audit whose norms all have a result newer than their sources prints it and ends without a slot; RUSTB_FIRST=1 (the watcher) goes to the front of the line.
// A run without a capacity grant waits in line holding nothing, then books itself through `repo capacity run`; a run that already has a grant starts at once. Norms are read one after the other.
import { createRequire } from "node:module";
import { readFileSync, existsSync, readdirSync, mkdirSync, rmSync, writeFileSync, statSync, renameSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawn } from "node:child_process";
import { homedir } from "node:os";
const [NORM_MEGABYTES, ENTRY_MEGABYTES] = [1280, 5120];

// 🚦️ Always booked, and nothing is held while waiting: one self-booked audit at a time waits for its turn before it asks for memory; norms are read one child process each.
const STAGE = process.env.RUSTB_STAGE;
const ROOT = resolve(import.meta.dirname, "../../../../../../..");
const RESULTS = join(import.meta.dirname, "🗑️generated", "rustB-audit-results");
const PLAIN = ["ENTRY", "ROOT", "OVERLAY", "SHARED", "TARGET", "UNREAD", "LIST"].every((name) => !process.env[`RUSTB_${name}`]);

/** 🕰️ Newest modification of a Rust source or manifest below `folder`. */
function newest(folder, skip = []) {
  let latest = 0;
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (skip.includes(entry.name) || ["target", "node_modules", "🗑️generated"].includes(entry.name)) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) latest = Math.max(latest, newest(path, skip));
    else if (entry.name.endsWith(".rs") || entry.name === "Cargo.toml") latest = Math.max(latest, statSync(path).mtimeMs);
  }
  return latest;
}

/** 🗃️ The kept result of each norm that is newer than its live folder, the frozen shared sources and this script. */
function kept(norms) {
  try {
    const frozen = join(homedir(), "norm-frozen");
    const artifacts = join(ROOT, "✏️s/🔌️plugins/📕️norm/🗿️artifacts");
    let shared;
    return norms.map((norm) => {
      const file = join(RESULTS, `${norm}.json`);
      if (!PLAIN || !existsSync(file)) return undefined;
      const result = JSON.parse(readFileSync(file, "utf8"));
      shared ??= Math.max(newest(join(frozen, "🧰️framework")), newest(join(frozen, "✏️s/🔌️plugins/📕️norm"), ["🗿️artifacts"]), statSync(import.meta.filename).mtimeMs);
      const folder = readdirSync(artifacts).find((name) => name.replace(/^.*\ufe0f/u, "") === norm);
      return folder && result.started > Math.max(shared, newest(join(artifacts, folder))) ? result : undefined;
    });
  } catch {
    return norms.map(() => undefined);
  }
}

const clock = (time) => new Date(time).toTimeString().slice(0, 8);

/** 📮️ Ends the run at once, without waiting or a slot, when every asked norm has a kept result. */
async function answered() {
  const norms = process.argv.slice(2);
  const found = kept(norms);
  if (!norms.length || !found.every(Boolean)) return;
  norms.forEach((norm, at) => console.error([`rustB-audit: ${norm} answered from ${join(RESULTS, `${norm}.txt`)}, audited ${clock(found[at].started)}`, ...found[at].notes].join("\n")));
  const lines = [...new Set(found.flatMap((result) => result.findings))].sort();
  await new Promise((done) => process.stdout.write(lines.length ? `${lines.join("\n")}\n` : "", done));
  process.exit(0);
}

/** 🖨️ Keeps the result of one live norm audit. */
function keep(norm, started, findings, notes) {
  mkdirSync(RESULTS, { recursive: true });
  const seconds = Math.round((Date.now() - started) / 1000);
  const text = [`# ${norm}: audited ${clock(started)} in ${seconds} s (shared from ~/norm-frozen, norm folder live)`, `findings: ${findings.length}`, ...findings, ...notes, ""].join("\n");
  for (const [name, body] of [[`${norm}.txt`, text], [`${norm}.json`, JSON.stringify({ started, seconds, findings, notes })]]) {
    writeFileSync(join(RESULTS, `${name}.${process.pid}`), body);
    renameSync(join(RESULTS, `${name}.${process.pid}`), join(RESULTS, name));
  }
}

/** 🎫️ Waits until every live ticket drawn earlier in this line is gone; a dead owner's ticket is dropped. */
async function turn() {
  const folder = join(ROOT, ".cache", "rustB-audit-line", "booking");
  mkdirSync(folder, { recursive: true });
  const mine = `${String(process.env.RUSTB_FIRST ? 0 : Date.now()).padStart(15, "0")}-${process.pid}`;
  writeFileSync(join(folder, mine), "");
  process.on("exit", () => rmSync(join(folder, mine), { force: true }));
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, () => process.exit(130));
  const alive = (pid) => {
    try {
      process.kill(pid, 0);
      return true;
    } catch (error) {
      return error.code === "EPERM";
    }
  };
  let told;
  for (;;) {
    await new Promise((done) => setTimeout(done, told === undefined ? 100 : 2000));
    const ahead = readdirSync(folder).filter((name) => name < mine).filter((name) => alive(Number(name.split("-")[1])) || (rmSync(join(folder, name), { force: true }), false));
    if (!ahead.length) return;
    if (told !== ahead.length) await answered();
    if (told !== ahead.length) console.error(`rustB-audit waits in line: ${ahead.length} ahead, pid ${ahead[0].split("-")[1]} runs or is next`);
    told = ahead.length;
  }
}
const run = (command, args, options) =>
  new Promise((done, failed) => {
    const child = spawn(command, args, options);
    const chunks = [];
    const notes = [];
    child.stdout?.on("data", (chunk) => chunks.push(chunk));
    child.stderr?.on("data", (chunk) => (notes.push(chunk), process.stderr.write(chunk)));
    child.on("error", failed);
    child.on("close", (code) => done({ code: code ?? 1, text: Buffer.concat(chunks).toString("utf8"), notes: Buffer.concat(notes).toString("utf8") }));
  });
await answered();
if (STAGE !== "norm") {
  for (const name of ["RUSTB_ROOT", "RUSTB_OVERLAY"]) if (process.env[name]) process.env[name] = resolve(process.env[name]);
  const self = [import.meta.filename, ...process.argv.slice(2)];
  if (!STAGE && !process.env.SEMIO_HOST_CAPACITY_GRANT) {
    await turn();
    const booking = ["capacity", "run", `--memory=${process.env.RUSTB_ENTRY ? ENTRY_MEGABYTES : NORM_MEGABYTES}`, "--cpu=1"];
    const queued = Date.now();
    let result;
    do result = await run("repo", [...booking, `--queued-since=${queued}`, "--", process.execPath, ...self], { cwd: ROOT, stdio: "inherit", env: { ...process.env, RUSTB_STAGE: "booked" } });
    while (result.code === 75);
    process.exit(result.code);
  }
  const granted = Number(JSON.parse(process.env.SEMIO_HOST_CAPACITY_PLAN ?? "{}").memoryMegabytes);
  const needed = process.env.RUSTB_ENTRY ? ENTRY_MEGABYTES : NORM_MEGABYTES;
  if (granted < needed) console.error(`rustB-audit: the grant of ${granted} MB is smaller than the ${needed} MB this run takes; start it without repo capacity run`);
  if (!process.env.RUSTB_ENTRY) {
    const lines = new Set();
    let failure = 0;
    for (const norm of process.argv.slice(2)) {
      const [known] = kept([norm]);
      const started = Date.now();
      const result = known ? undefined : await run(process.execPath, [import.meta.filename, norm], { stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, RUSTB_STAGE: "norm" } });
      const findings = known?.findings ?? result.text.split("\n").filter(Boolean);
      for (const line of findings) lines.add(line);
      const open = (known?.notes.join("\n") ?? result.notes).match(/not judged: (\d+) names in our crates, (\d+) names of outside crates/);
      console.error([result?.code ? `rustB-audit: ${norm} failed with exit ${result.code}, nothing was judged` : `rustB-audit: ${norm} read, ${findings.length} findings, not judged: ${open?.[1]} names in our crates, ${open?.[2]} of outside crates`, ...findings].join("\n"));
      if (known) console.error(known.notes.join("\n"));
      else if (PLAIN && !result.code) keep(norm, started, findings, result.notes.split("\n").filter((line) => line && !line.startsWith("rustB-audit")));
      failure ||= result?.code ?? 0;
    }
    if (lines.size) process.stdout.write(`${[...lines].sort().join("\n")}\n`);
    process.exitCode = failure;
    await new Promise((done) => process.stdout.write("", done));
    process.exit(failure);
  }
}

const ENTRY = process.env.RUSTB_ENTRY;
const LIVE = process.env.RUSTB_ROOT ?? resolve(import.meta.dirname, "../../../../../../..");
const FROZEN = process.env.RUSTB_ROOT ?? join(homedir(), "norm-frozen");
const PLUGIN = "✏️s/🔌️plugins/📕️norm";
const ARTIFACTS = `${PLUGIN}/🗿️artifacts/`;
const require = createRequire(join(resolve(import.meta.dirname, "../../../../../../.."), "package.json"));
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
const seeded = new Map();
const exists = (path) => seeded.has(path) || existsSync(placed(path));
const read = (path) => seeded.get(path) ?? readFileSync(placed(path), "utf8");
const short = (path) => path.replace(FROZEN + "/", "").replace(ARTIFACTS, "").replace(PLUGIN, "norm:");

const workspace = toml(read(join(FROZEN, PLUGIN, "Cargo.toml")));
const crates = new Map();

function crateAt(dir) {
  if (crates.has(dir)) return crates.get(dir);
  const manifest = toml(read(join(dir, "Cargo.toml")));
  const crate = { dir, name: manifest.package?.name, deps: new Map(), devDeps: new Map(), table: manifest.features ?? {}, edges: [], features: new Set() };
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
  const collect = (table, into, when, build) => {
    for (const [key, value] of Object.entries(table ?? {})) {
      let spec = value;
      let root = dir;
      if (spec?.workspace) {
        const base = shared.workspace?.dependencies?.[key];
        [spec, root] = [{ ...base, optional: value.optional, features: [...(base?.features ?? []), ...(value.features ?? [])] }, own];
      }
      const path = spec?.path ? resolve(root, spec.path) : null;
      const found = path && exists(join(path, "Cargo.toml")) ? path : null;
      into.set(key.replaceAll("-", "_"), found);
      if (into === crate.deps) crate.edges.push({ key, path: found, when, build, optional: spec?.optional === true, defaults: spec?.["default-features"] !== false, features: spec?.features ?? [] });
    }
  };
  const targets = [[null, manifest], ...Object.entries(manifest.target ?? {})];
  for (const [when, table] of targets) {
    collect(table.dependencies, crate.deps, when);
    collect(table["build-dependencies"], crate.deps, when, true);
    collect(table["dev-dependencies"], crate.devDeps, when);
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
const TARGET = process.env.RUSTB_TARGET;
const platform = (triple) => {
  const [arch, ...rest] = triple.split("-");
  const wasm = arch.startsWith("wasm");
  const os = rest.includes("darwin") ? "macos" : /^wasip/.test(rest[0]) || rest[0] === "wasi" ? "wasi" : rest.includes("linux") ? "linux" : rest.includes("windows") ? "windows" : "unknown";
  return { target_arch: arch, target_os: os, target_family: wasm ? "wasm" : os === "windows" ? "windows" : "unix", target_env: rest[0] === "wasip2" ? "p2" : "", target_vendor: rest.includes("apple") ? "apple" : "unknown", target_pointer_width: wasm ? "32" : "64", target_endian: "little", panic: wasm ? "abort" : "unwind" };
};
const TARGETS = TARGET && { target: platform(TARGET), host: platform("aarch64-apple-darwin") };
function holds(predicate, crate) {
  const tokens = predicate.match(/"[^"]*"|\w+|[(),=]/g) ?? [];
  let at = 0;
  const next = () => {
    const word = tokens[at++];
    if (tokens[at] === "(") {
      at++;
      const inner = [];
      while (at < tokens.length && tokens[at] !== ")") { inner.push(next()); if (tokens[at] === ",") at++; }
      at++;
      return word === "all" ? inner.every(Boolean) : word === "any" ? inner.some(Boolean) : word === "not" ? !inner[0] : false;
    }
    const environment = TARGETS[crate?.host ? "host" : "target"];
    if (tokens[at] !== "=") return word === environment.target_family;
    const value = tokens[(at += 2) - 1].slice(1, -1);
    return word === "feature" ? crate?.features?.has(value) ?? false : environment[word] === value;
  };
  return next();
}
function strip(text, crate) {
  const spans = [];
  const visit = (node) => {
    const inactive = /^#!?\[cfg\(([\s\S]*)\)\]$/.exec(node.type.endsWith("attribute_item") ? node.text : "");
    if (inactive && !holds(inactive[1], crate)) {
      if (node.type === "inner_attribute_item") return spans.push([node.parent.startIndex, node.parent.endIndex]);
      let target = node.nextNamedSibling;
      while (target && ["attribute_item", "line_comment", "block_comment"].includes(target.type)) target = target.nextNamedSibling;
      const whole = ["match_arm", "field_initializer"].includes(node.parent.type) || !target ? node.parent : null;
      let end = (whole ?? target).endIndex;
      end += /^\s*[,;]/.exec(text.slice(end))?.[0].length ?? 0;
      return spans.push([whole ? whole.startIndex : node.startIndex, end]);
    }
    for (const child of node.namedChildren) visit(child);
  };
  visit(parser.parse((index) => text.slice(index, index + 16384)).rootNode);
  for (const [from, to] of spans) text = text.slice(0, from) + text.slice(from, to).replace(/[^\n]/g, " ") + text.slice(to);
  return text;
}
/** 🕳️ Re-parses a dependency file without its function bodies, which only judged files are read for; line numbers stay. */
function hollow(tree, text) {
  const spans = [];
  const visit = (node) => {
    if (node.type !== "function_item") return node.namedChildren.forEach(visit);
    const body = node.childForFieldName("body");
    if (body && body.endIndex - body.startIndex > 2) spans.push([body.startIndex + 1, body.endIndex - 1]);
  };
  visit(tree.rootNode);
  if (!spans.length) return tree;
  let kept = "";
  let at = 0;
  for (const [from, to] of spans) {
    kept += text.slice(at, from) + "\n".repeat(text.slice(from, to).split("\n").length - 1);
    at = to;
  }
  kept += text.slice(at);
  tree.delete();
  return parser.parse((index) => kept.slice(index, index + 16384));
}
const bare = new Set();
const parse = (file, crate) => {
  const judged = !crate || own.includes(crate.dir);
  if (!trees.has(file) || (judged && crate && bare.has(file))) {
    // Constructs this grammar predates, rewritten without moving a line.
    let text = read(file).replace(/\bunsafe extern\b/g, "extern").replace(/&raw (mut|const) /g, "&mut ").replace(/(?<![\w\\'"])c"/g, '"').replace(/@ \d+\.\.(?!=|\d)/g, "@ _")
      .replace(/\bwhere(\s+)(?:'\w+\s*:\s*'\w+(?:\s*\+\s*'\w+)*|Self\s*:\s*'\w+)(\s*,(?=\s*[\w']))?,?/g, (_, gap, more) => (more ? `where${gap}` : ""))
      .replace(/\s*\+\s*\?Sized\b/g, "").replace(/(const \w+\s*:\s*usize)\s*=\s*[\w:]+(?=\s*[>,])/g, "$1");
    if (TARGET && /cfg\(/.test(text)) text = strip(text, crate);
    const tree = parser.parse((index) => text.slice(index, index + 16384));
    trees.set(file, judged ? tree : hollow(tree, text));
    if (judged) bare.delete(file);
    else bare.add(file);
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
  const put = (item) => (declared.add(name), add(mod.items, name, { ...item, node, file, mod }));
  if (["struct_item", "enum_item", "union_item", "trait_item", "type_item", "const_item", "static_item"].includes(node.type) && file.includes(`${PLUGIN}/`)) ownNames.add(name);
  if (node.type === "function_item" || node.type === "function_signature_item") {
    const item = { kind: "fn", ...parameters(node), attributed: attributes.some((attribute) => !/#\[(cfg|doc|allow|must_use|inline|test|expect|deny|track_caller)/.test(attribute)) };
    put(item);
    add(functions, name, item);
    for (const attribute of attributes) for (const [, derive] of attribute.matchAll(/proc_macro_derive\(\s*(\w+)/g)) declared.add(derive);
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
      if (found) walk(child, parse(found, mod.crate).rootNode, found, pathAttribute || found.endsWith("mod.rs") ? dirname(found) : join(dirname(found), name));
      else {
        child.open = true;
        fault(file, node.startPosition.row + 1, `module file missing for mod ${name}${pathAttribute ? ` (${pathAttribute})` : ""}`);
      }
    }
  } else if (["struct_item", "enum_item", "union_item"].includes(node.type)) {
    const body = node.childForFieldName("body");
    if (node.type === "enum_item") for (const child of body.namedChildren) declared.add(child.childForFieldName("name")?.text);
    if (node.type === "enum_item") put({ kind: "enum", variants: new Set(body.namedChildren.filter((child) => child.type === "enum_variant").map((child) => child.childForFieldName("name").text)) });
    else put({ kind: "struct", fields: body?.type === "field_declaration_list" ? body.namedChildren.filter((child) => child.type === "field_declaration").map((child) => ({ name: child.childForFieldName("name").text, optional: attributesOf(child).some((attribute) => attribute.startsWith("#[cfg")) })) : null, attributed: attributes.some((attribute) => !/#\[(cfg|doc|allow|derive|serde|non_exhaustive|repr|must_use|expect|value|schema|artifact|state|dsl|pack)/.test(attribute)) });
  } else if (node.type === "trait_item") {
    const members = [];
    for (const child of node.childForFieldName("body").namedChildren) {
      const member = child.childForFieldName("name")?.text;
      if (child.type === "function_item" || child.type === "function_signature_item") {
        members.push({ name: member, required: child.type === "function_signature_item", ...parameters(child) });
        add(functions, member, { kind: "fn", ...parameters(child) });
        declared.add(member);
        add(associated, name, member);
      } else if (child.type === "associated_type") members.push({ name: member, required: !child.childForFieldName("default_type"), type: true });
      else if (child.type === "const_item") members.push({ name: member, required: !child.childForFieldName("value"), type: true });
    }
    for (const entry of members) if (entry.self) (traitMethods.get(entry.name) ?? traitMethods.set(entry.name, new Map()).get(entry.name)).set(`${mod.crate.ident}::${name}@${file}`, name);
    put({ kind: "trait", key: `${mod.crate.ident}::${name}@${file}`, members, open: node.childForFieldName("body").namedChildren.some((child) => child.type === "macro_invocation") });
  } else if (["type_item", "const_item", "static_item"].includes(node.type)) put({ kind: node.type.split("_")[0] });
  else if (node.type === "macro_definition") {
    for (const [word] of node.text.matchAll(/\w+/g)) declared.add(word);
    for (const match of node.text.matchAll(/\bfn\s+(\w+)/g)) inherent.add(match[1]);
    put({ kind: "macro" });
    let root = mod;
    while (root.parent) root = root.parent;
    add(root.items, name, { kind: "macro" });
  }
}

function walk(mod, body, file, base) {
  (mod.sources ??= []).push({ nodes: body.namedChildren, file });
  if (body.namedChildren.some((node) => ["inner_attribute_item", "shebang"].includes(node.type) && /cfg\((all\()?test\b/.test(node.text))) mod.test = true;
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
        if (child.type === "function_item" && !node.childForFieldName("trait")) inherent.add(name);
        if (name) (declared.add(name), add(associated, type, name));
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
    } else if (node.type === "foreign_mod_item") {
      for (const child of node.childForFieldName("body")?.namedChildren ?? []) {
        const name = child.childForFieldName("name")?.text;
        if (name) (declared.add(name), add(mod.items, name, { kind: "foreign" }));
      }
    }
    else declare(mod, node, file, base);
  }
}

function invocation(mod, node, file, base) {
  const include = node.text.match(/^include!\s*\(\s*"(.*)"\s*\)$/s);
  if (include) {
    const found = join(dirname(file), include[1]);
    if (exists(found)) walk(mod, parse(found, mod.crate).rootNode, found, dirname(found));
    else fault(file, node.startPosition.row + 1, `include file missing ${include[1]}`);
  } else {
    mod.open = true;
    for (const [word] of node.text.matchAll(/\w+/g)) declared.add(word);
  }
}

function load(crate) {
  if (crate.root) return crate.root;
  crate.root = module(crate, "crate", null, false);
  if (exists(crate.lib)) walk(crate.root, parse(crate.lib, crate).rootNode, crate.lib, dirname(crate.lib));
  else crate.root.open = true;
  if (crate.macros) crate.root.open = true;
  return crate.root;
}

const UNKNOWN = { kind: "unknown" };
/** 🚪️ A name that an explicit path or import takes out of our crates. */
const OUTSIDE = { unknown: true, external: true };
const PRELUDE = new Set(["drop", "size_of", "size_of_val", "align_of", "std", "core", "alloc", "Self", "self", "Vec", "String", "Option", "Result", "Box", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "bool", "char", "str", "Default", "Clone", "Iterator", "ToString", "From", "Into", "Ord", "PartialEq", "Eq", "Some", "None", "Ok", "Err", "Drop", "Send", "Sync", "Copy", "Sized", "AsRef", "ToOwned", "IntoIterator", "Extend", "FromIterator", "PartialOrd", "Fn", "FnMut", "FnOnce", "TryFrom", "TryInto", "DoubleEndedIterator", "ExactSizeIterator", "Unpin", "AsMut"]);

function externRoot(crate, name, test) {
  if (crate.aliases?.has(name)) return crate.aliases.get(name) === "self" ? load(crate) : externRoot(crate, crate.aliases.get(name), test);
  if (name === crate.ident) return load(crate);
  // An unrenamed dependency is known by its library name, not by its package name.
  const library = () => [...crate.deps, ...(test ? crate.devDeps : [])].find(([key, path]) => path && crateAt(path).ident === name && key === crateAt(path).name.replaceAll("-", "_"))?.[1];
  const dir = crate.deps.has(name) ? crate.deps.get(name) : test && crate.devDeps.has(name) ? crate.devDeps.get(name) : library();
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
  let external = false;
  for (const use of mod.uses) {
    if (use.alias !== name || use.seeking) continue;
    use.seeking = true;
    const target = follow(mod, use.path, use.test, seen);
    use.seeking = false;
    if (target.items) found.push(...target.items);
    else if (target.module) found.push({ kind: "mod", module: target.module });
    else if (target.unknown) [unknown, external] = [true, external || Boolean(target.external)];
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
  return found.length ? { items: found } : { unknown, external };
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
    if (root === UNKNOWN) return OUTSIDE;
    if (root) [current, index] = [root, index + 1];
    else if (PRELUDE.has(first)) return OUTSIDE;
    else {
      const inGlob = member(mod, first, seen);
      if (!inGlob.items) return inGlob.unknown ? { unknown: true, external: inGlob.external } : { failed: first, at: 0 };
    }
  }
  if (!current) return { unknown: true };
  if (index === path.length) return { module: current };
  for (; index < path.length; index++) {
    const name = path[index];
    const found = member(current, name, seen);
    if (!found.items) return found.unknown ? { unknown: true, external: found.external } : { failed: name, at: index, where: current };
    const last = index === path.length - 1;
    if (last) return found.items[0].kind === "mod" ? { module: found.items[0].module, items: found.items } : { items: found.items };
    const next = found.items.find((item) => item.kind === "mod" && member(item.module, path[index + 1], new Set(seen)).items) ?? found.items.find((item) => item.kind === "mod") ?? found.items[0];
    if (next.kind === "mod") current = next.module;
    else {
      const rest = path[index + 1];
      if (next.kind === "enum" && next.variants.has(rest)) return { items: [{ kind: "variant" }] };
      if (["enum", "struct", "trait"].includes(next.kind)) {
        const known = associated.get(name) ?? [];
        if (known.includes(rest) || known.includes("*") || functions.has(rest) || [...associated.values()].some((members) => members.includes(rest))) return { unknown: true };
        return { failed: rest, at: index + 1, soft: true };
      }
      return { unknown: true };
    }
  }
  return { module: current };
}

const STD_METHODS = new Set("get_or_insert_default into_boxed_str wrapping_mul wrapping_sub wake_by_ref fetch_update with_file_name reserve_exact checked_add_signed floor_char_boundary is_ascii_alphabetic duration_since copy_within split_at_mut __dsl_to_record recover_admit recover_take is_null is_boolean is_number is_string is_array is_object is_i64 is_u64 is_f64 len is_empty iter iter_mut into_iter map filter filter_map find find_map any all count collect cloned copied clone to_string to_owned into as_str as_ref as_mut unwrap unwrap_or unwrap_or_else unwrap_or_default expect expect_err unwrap_err ok err ok_or ok_or_else and_then or_else is_some is_none is_ok is_err is_some_and is_none_or push push_str pop insert remove get get_mut first last contains contains_key starts_with ends_with split split_once trim join concat extend retain sort sort_by sort_by_key dedup reverse rev enumerate zip chain skip take step_by fold sum product min max min_by max_by min_by_key max_by_key position rposition flat_map flatten nth next peekable chunks windows keys values values_mut entry or_insert or_insert_with or_default lines chars bytes char_indices format parse replace to_lowercase to_uppercase abs sqrt powi powf floor ceil round max clamp is_finite to_bits from_bits total_cmp partial_cmp cmp eq ne lt le gt ge hash fmt write_str write_fmt as_slice as_bytes as_array as_object as_f64 as_u64 as_i64 as_bool is_null is_string is_array is_object pointer saturating_sub saturating_add saturating_mul checked_add checked_sub checked_mul checked_div wrapping_add div_ceil rem_euclid is_multiple_of try_into try_from to_vec into_boxed_slice borrow borrow_mut lock read write send recv spawn kind to_path_buf display exists is_dir is_file extension file_name file_stem parent with_extension strip_prefix strip_suffix read_dir path metadata canonicalize components take_while skip_while map_while scan inspect cycle last_mut split_at split_off drain truncate resize clear reserve capacity append binary_search binary_search_by_key sort_unstable sort_unstable_by sort_unstable_by_key is_subset is_superset is_disjoint difference union intersection symmetric_difference trim_start trim_end trim_start_matches trim_end_matches split_whitespace rsplit rsplit_once splitn matches match_indices find_char rfind char_len is_ascii_digit is_ascii_alphanumeric is_ascii_lowercase is_ascii_uppercase is_alphanumeric is_alphabetic is_numeric is_whitespace is_uppercase is_lowercase to_ascii_lowercase to_ascii_uppercase eq_ignore_ascii_case encode_utf8 len_utf8 as_deref as_deref_mut transpose zip_with xor and or not then then_some filter_entry from_fn min_element ln log10 log2 exp sin cos tan atan atan2 asin acos hypot signum mul_add recip to_radians to_degrees trunc fract is_sign_negative is_nan rem add sub mul div neg try_fold reduce unzip partition max_element contains_point iter_names leak as_ptr into_keys into_values first_key_value last_key_value range get_or_insert_with replace_range char_count unwrap_unchecked into_inner elapsed as_millis as_secs is_char_boundary repeat escape_default is_sorted chunks_exact concat_idents abs_diff pow checked_pow count_ones leading_zeros type_name is_positive is_negative flush read_to_string write_all map_or map_or_else to_string_lossy wait_with_output stdout stdin stderr get_or_init sin_cos extend_from_slice as_secs_f64 arg args output status success try_reserve_exact try_reserve is_gt is_le is_lt is_ge command_id pointer_mut is_u64 env is_infinite is_ascii_hexdigit is_ascii split_last split_first to_be_bytes to_le_bytes from_le_bytes clone_from write_char then_with trim_matches debug_struct finish_non_exhaustive finish field is_ok_and next_power_of_two split_ascii_whitespace dedup_by cosh as_os_str ancestors copy_from_slice __dsl_to_record_controlled get_or_insert each_ref next_down binary_search_by fetch_add load store to_str replacen is_eq exp_m1 ln_1p unsigned_abs try_for_each is_control cbrt copysign by_ref next_up sinh tanh front_mut back_mut back".split(" "));

const traitMethods = new Map();
const ownNames = new Set();
const DECLARATIONS = new Set(["struct_item", "enum_item", "union_item", "trait_item", "type_item", "associated_type", "const_item", "static_item", "type_parameter", "constrained_type_parameter", "optional_type_parameter", "const_parameter"]);
const inherent = new Set();
const declared = new Set();
const unjudged = new Map();

/** 🌫️ A path the resolver cannot follow: a finding when nothing that was read declares its last name, else counted as not judged. */
function unsure(crate, file, line, text, result) {
  const name = text.replace(/::<.*>/s, "").replace(/\s/g, "").split("::").at(-1);
  if (!result.external && /^\w+$/.test(name) && !name.startsWith("__") && !["self", "super", "crate", "Self"].includes(name) && !declared.has(name)) fault(file, line, `unresolved ${text.replace(/\s+/g, "")} (${name} is declared nowhere) [${crate.name}]`);
  else unjudged.set(`${short(file)}:${line} ${name}`, { file, outside: Boolean(result.external) });
}

/** 🧲️ Traits a module's method calls can use: declared in it, imported by name, or brought in by a glob. */
function traitsIn(mod, seen = new Set()) {
  if (seen.has(mod)) return [];
  seen.add(mod);
  const keys = [...mod.items.values()].flat().filter((item) => item.kind === "trait").map((item) => item.key);
  for (const use of mod.uses) keys.push(...imported(mod, use, false, seen));
  for (const glob of mod.globs) keys.push(...imported(mod, glob, true, seen));
  return keys;
}

function imported(mod, use, glob, seen) {
  const target = follow(mod, use.path, use.test);
  if (!glob) return target.items ? target.items.filter((item) => item.kind === "trait").map((item) => item.key) : [use.path.at(-1)];
  return target.module ? traitsIn(target.module, seen) : [];
}

/** 🧷️ Reports a method that only traits define when none of them is imported, bound or named as a trait object where it is called. */
function traitScope(crate, mod, node, file, name, line) {
  const traits = traitMethods.get(name);
  if (!traits || inherent.has(name) || STD_METHODS.has(name) || mod.open) return;
  const visible = new Set(traitsIn(mod));
  const headers = [];
  for (let scope = node; scope; scope = scope.parent) {
    if (["function_item", "impl_item", "trait_item"].includes(scope.type)) headers.push(scope.text.slice(0, (scope.childForFieldName("body")?.startIndex ?? scope.endIndex) - scope.startIndex));
    if (scope.type !== "block") continue;
    for (const child of scope.namedChildren) {
      if (child.type === "trait_item") headers.push(`trait ${child.childForFieldName("name").text}`);
      if (child.type !== "use_declaration") continue;
      const uses = [];
      pathsOfUse(child.childForFieldName("argument"), [], uses);
      for (const use of uses) for (const key of imported(mod, use, use.glob, new Set())) visible.add(key);
    }
  }
  if ([...traits].some(([key, trait]) => visible.has(key) || visible.has(trait))) return;
  const source = read(file);
  const named = (trait) => headers.some((header) => new RegExp(`(\\btrait|\\bimpl(<[^{]*>)?|\\bdyn|(?<!:):(?!:)|\\+)\\s*(\\w+::)*${trait}\\b`).test(header)) || new RegExp(`\\bdyn\\s+(\\w+::)*${trait}\\b`).test(source);
  if ([...traits.values()].some(named)) return;
  fault(file, line, `method .${name}( needs a trait in scope: ${[...traits.keys()].map((key) => key.split("@")[0]).join(" or ")} [${crate.name}]`);
}

/** 🪢️ Reports a `let` closure with an untyped string parameter that borrows from several calls or a loop: rustc infers one lifetime for all of them. */
function closureLifetime(crate, node, file) {
  const closure = node.childForFieldName("value");
  const name = node.childForFieldName("pattern");
  if (closure?.type !== "closure_expression" || name?.type !== "identifier" || node.parent.type !== "block") return;
  const params = closure.childForFieldName("parameters").namedChildren.filter((child) => child.type === "identifier").map((child) => child.text);
  if (!params.length) return;
  const matched = params.some((param) => new RegExp(`\\bmatch\\s+${param}\\s*\\{\\s*"`).test(closure.text));
  const block = node.parent;
  const text = block.text;
  const calls = [];
  for (const match of text.matchAll(new RegExp(`(?<![\\w.:])${name.text}\\s*\\(`, "g"))) {
    const open = match.index + match[0].length;
    if (block.startIndex + match.index < node.endIndex) continue;
    let depth = 1;
    let end = open;
    for (; end < text.length && depth; end++) depth += text[end] === "(" ? 1 : text[end] === ")" ? -1 : 0;
    let looped = false;
    for (let scope = block.tree.rootNode.descendantForIndex(block.startIndex + match.index); scope && scope.startIndex > block.startIndex; scope = scope.parent)
      looped ||= ["for_expression", "while_expression", "loop_expression"].includes(scope.type);
    calls.push({ argument: text.slice(open, end - 1).trim(), looped });
  }
  const borrowed = calls.some(({ argument }) => argument.startsWith("&") || argument.includes(".as_str()"));
  if (!borrowed && !(matched && calls.some(({ argument }) => !/^"[^"]*"$/.test(argument)))) return;
  if (calls.length < 2 && !calls.some((call) => call.looped)) return;
  hints.set(`hint: ${short(file)}:${node.startPosition.row + 1} ` + `closure ${name.text} takes an untyped parameter and is called with borrows ${calls.length} times${calls.some((call) => call.looped) ? " inside a loop" : ""}: write the type, ${matched || calls.some((call) => call.argument.includes(".as_str()")) ? `|${params[0]}: &str|` : `|${params[0]}: &T|`} [${crate.name}]`, file);
}

const hints = new Map();

/** 🗜️ Hints at `clamp` calls with a computed bound whose order the enclosing function does not show; `clamp` panics on `min > max` or NaN. */
function clampOrder(node, callee, file) {
  const bounds = node.childForFieldName("arguments").namedChildren.filter((child) => !child.type.includes("comment")).map((child) => child.text.replace(/\s+/g, ""));
  if (callee.childForFieldName("field").text !== "clamp" || bounds.length !== 2) return;
  const [low, high] = bounds;
  const fixed = (text) => /^-?(\d[\d_]*(\.\d*)?(e-?\d+)?(_?[fiu](8|16|32|64|size))?|(\w+::)*[A-Z][A-Z0-9_]*(\.\d)?)$/.test(text);
  if (fixed(low) && fixed(high)) return;
  if (/^0(_?[iu]\w+)?$/.test(low) && /(\.len\(\)|\.saturating_sub\([^()]*\))(-1)?$/.test(high)) return;
  let scope = node;
  while (scope.parent && scope.type !== "function_item") scope = scope.parent;
  const body = scope.text.replace(/\s+/g, " ");
  const quote = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const [a, b] = [quote(low), quote(high)];
  const shown = [`(?<![\\w.])${b} ?>=? ?${a}(?![\\w.])`, `(?<![\\w.])${a} ?<=? ?${b}(?![\\w.])`, `\\blet (mut )?${b} = [^;]*\\.max\\(${a}\\)`, `\\blet (mut )?${a} = [^;]*\\.min\\(${b}\\)`];
  if (high.endsWith(`.max(${low})`) || low.endsWith(`.min(${high})`) || high === `-${low}` && /abs\(\)$/.test(low) || shown.some((pattern) => new RegExp(pattern).test(body))) return;
  const line = callee.childForFieldName("field").startPosition.row + 1;
  hints.set(`hint: ${short(file)}:${line} .clamp(${low}, ${high}): the function does not show min <= max`, file);
}

function check(crate, mod, node, file, test) {
  if (ENTRY && node.type !== "source_file" && /#\[cfg\((windows|target_os\s*=\s*"(linux|windows)"|not\(unix\))\)/.test(attributesOf(node).join())) return;
  if (ENTRY && (mod.test || (node.type !== "source_file" && /#\[cfg\((all\()?test\b/.test(attributesOf(node).join())))) return;
  const line = () => node.startPosition.row + 1;
  const under = test || /cfg\((all\()?test\b/.test(attributesOf(node).join());
  if (node.type === "macro_definition" || node.type === "attribute_item" || node.type === "use_declaration") return;
  if (node.type === "mod_item") return;
  if (node.type === "let_declaration") closureLifetime(crate, node, file);
  const generic = (name) => {
    for (let scope = node; scope; scope = scope.parent)
      if (scope.childForFieldName("type_parameters")?.text.match(new RegExp(`\\b${name}\\b`))) return true;
    return false;
  };
  const local = (name) => {
    for (let scope = node.parent; scope; scope = scope.parent)
      if (scope.type === "block" && scope.namedChildren.some((child) => child.childForFieldName("name")?.text === name || (child.type === "foreign_mod_item" && new RegExp(`\\bfn ${name}\\b`).test(child.text)) || (child.type === "use_declaration" && new RegExp(`\\b${name}\\b|\\*`).test(child.text)))) return true;
    return false;
  };
  const resolvePath = (text) => {
    const path = text.replace(/::<.*>/s, "").replace(/\s/g, "").split("::");
    if (generic(path[0]) || local(path[0]) || path[0].startsWith("<")) return { unknown: true, local: true };
    return follow(mod, path, under);
  };
  const report = (text, result) => {
    if (result.unknown && !result.local) return unsure(crate, file, line(), text, result);
    if (result.failed === undefined || result.failed.startsWith("__")) return;
    if (/^[a-z]\w*(_\w+)+$/.test(result.failed) && result.at === 0 && !externRoot(crate, result.failed, true) && [...crates.values()].some((other) => other.ident === result.failed)) fault(file, line(), `crate ${result.failed} is not a dependency of ${crate.name}`);
    else fault(file, line(), `unresolved ${text.replace(/\s+/g, "")} (no ${result.failed}${result.where ? ` in ${result.where.crate.ident}::${result.where.name}` : ""}) [${crate.name}]`);
  };
  if ((node.type === "scoped_identifier" || node.type === "scoped_type_identifier") && node.parent.type !== "scoped_identifier" && node.parent.type !== "scoped_type_identifier" && !node.text.startsWith("<")) report(node.text, resolvePath(node.text));
  const bare = node.type === "type_identifier" || (node.type === "identifier" && /^[A-Z][A-Z0-9]*_[A-Z0-9_]*$/.test(node.text));
  const bound = node.parent.type === "type_binding" && node.parent.childForFieldName("name")?.startIndex === node.startIndex;
  if (bare && !bound && ownNames.has(node.text) && !/^scoped_/.test(node.parent.type) && !(DECLARATIONS.has(node.parent.type) && node.parent.childForFieldName("name")?.startIndex === node.startIndex)) report(node.text, resolvePath(node.text));
  if (node.type === "call_expression") {
    const callee = node.childForFieldName("function");
    const method = callee.type === "generic_function" ? callee.childForFieldName("function") : callee;
    if (method?.type === "field_expression" && !under && !mod.test) clampOrder(node, method, file);
    if (method?.type === "field_expression") traitScope(crate, mod, node, file, method.childForFieldName("field").text, method.childForFieldName("field").startPosition.row + 1);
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
      const body = node.childForFieldName("body").namedChildren.filter((child) => child.type !== "attribute_item");
      const given = body.map((child) => (child.type === "field_initializer" ? child.childForFieldName("field")?.text ?? child.namedChildren[0]?.text : child.type === "shorthand_field_initializer" ? child.namedChildren.findLast((inner) => inner.type === "identifier")?.text : null)).filter(Boolean);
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
    const code = node.text.replace(/"(\\.|[^"\\])*"/g, (text) => `"${text.replace(/[^\n]/g, "")}"`);
    for (const match of code.matchAll(/\.\s*([a-z_]\w*)\s*(?:::<[^()]*>)?\(/g)) traitScope(crate, mod, node, file, match[1], line() + code.slice(0, match.index).split("\n").length - 1);
    for (const match of node.text.replace(/"(\\.|[^"\\])*"/g, '""').matchAll(/(?<![\w$:.])((?:crate|semio_\w+|super)(?:::\w+)+)/g)) report(match[1], follow(mod, match[1].split("::"), under));
    return;
  }
  for (const child of node.namedChildren) check(crate, mod, child, file, under);
}

function checkModules(crate, mod) {
  if (ENTRY && mod.test) return;
  for (const items of mod.items.values()) for (const item of items) if (item.kind === "mod" && item.mod === mod) checkModules(crate, item.module);
  for (const use of [...mod.uses, ...mod.globs]) {
    if (ENTRY && use.test) continue;
    use.seeking = true;
    const result = follow(mod, use.path, use.test);
    use.seeking = false;
    if (result.unknown && !use.glob) unsure(crate, use.file, use.line, use.path.join("::"), result);
    if (result.failed !== undefined) fault(use.file, use.line, `use ${use.path.join("::")}${use.glob ? "::*" : ""}: no ${result.failed}${result.where ? ` in ${result.where.crate.ident}::${result.where.name}` : ""} [${crate.name}]`);
  }
}

const norms = ENTRY ? [] : process.argv.slice(2);
const members = workspace.workspace.members.map((path) => join(FROZEN, PLUGIN, path)).filter((path) => exists(join(path, "Cargo.toml")));
const shared = norms.includes("shared");
const audited = new Set(norms.filter((norm) => norm !== "shared").flatMap((norm) => readdirSync(join(LIVE, ARTIFACTS)).filter((folder) => folder.endsWith(norm))));
function find(dir, out) {
  for (const entry of readdirSync(join(LIVE, dir.slice(FROZEN.length + 1)), { withFileTypes: true }))
    if (entry.isDirectory() && entry.name !== "target") find(join(dir, entry.name), out);
    else if (entry.name === "Cargo.toml") out.push(dir);
  return out;
}
const own = [...audited].flatMap((folder) => find(join(FROZEN, ARTIFACTS, folder), [])).filter((dir) => toml(read(join(dir, "Cargo.toml"))).package);
if (shared) own.push(...members.filter((dir) => !dir.startsWith(join(FROZEN, ARTIFACTS)) && toml(read(join(dir, "Cargo.toml"))).package));
const reported = (file) => ENTRY || norms.some((norm) => (norm === "shared" ? !file.includes(ARTIFACTS) : file.includes(`${norm}/`)));
const entries = ENTRY ? ENTRY.split(",").map((entry) => dirname(join(FROZEN, entry))) : [];
const CONTROLS = Boolean(process.env.RUSTB_CONTROLS);
const closure = CONTROLS ? [] : ENTRY ? [...entries] : [...own, ...members];
function unify(dir, features, host) {
  const crate = crateAt(dir);
  const before = crate.features.size;
  const first = crate.host === undefined;
  const demoted = crate.host === true && !host && !crate.macros;
  if (first || demoted) crate.host = crate.macros || host;
  const enable = (feature) => {
    if (crate.features.has(feature)) return;
    crate.features.add(feature);
    for (const next of crate.table[feature] ?? []) if (!next.includes("/") && !next.startsWith("dep:")) enable(next);
  };
  features.forEach(enable);
  if (!first && !demoted && crate.features.size === before) return;
  const requests = [...crate.features].flatMap((feature) => crate.table[feature] ?? []);
  for (const edge of crate.edges) {
    if (edge.when && !holds(edge.when.replace(/^cfg\(([\s\S]*)\)$/, "$1"), edge.build ? { host: true } : crate)) continue;
    const through = requests.filter((request) => request.split("/")[0].replace("?", "") === edge.key && request.includes("/")).map((request) => request.split("/")[1]);
    const wanted = !edge.optional || requests.includes(`dep:${edge.key}`) || crate.features.has(edge.key) || requests.some((request) => request.startsWith(`${edge.key}/`));
    if (wanted && edge.path) unify(edge.path, [...edge.features, ...through, ...(edge.defaults ? ["default"] : [])], crate.host || Boolean(edge.build));
  }
}
if (TARGET) {
  for (const dir of entries) unify(dir, ["default"], false);
  closure.length = 0;
  closure.push(...[...crates.values()].filter((crate) => crate.host !== undefined).map((crate) => crate.dir));
}
for (const dir of TARGET ? [] : closure) {
  const crate = crateAt(dir);
  for (const next of [...crate.deps.values(), ...(own.includes(dir) ? crate.devDeps.values() : [])]) if (next && !closure.includes(next)) closure.push(next);
}
if (ENTRY) {
  const wanted = process.argv.slice(2);
  own.push(...closure.filter((dir) => (!wanted.length || wanted.includes(crateAt(dir).name)) && !crateAt(dir).host));
  if (process.env.RUSTB_LIST) {
    console.log(closure.map((dir) => crateAt(dir).name).join("\n"));
    process.exit(0);
  }
}
for (const dir of ENTRY ? own : closure) load(crateAt(dir));
function judge(dir) {
  const crate = crateAt(dir);
  const roots = [{ root: load(crate), file: crate.lib, test: false }];
  for (const file of ENTRY ? [] : crate.tests.filter(exists)) {
    const root = module({ ...crate, ident: "__test", aliases: new Map(), deps: new Map([...crate.deps, ...crate.devDeps, [crate.ident, crate.dir]]) }, "crate", null, true);
    root.crate.root = root;
    walk(root, parse(file, root.crate).rootNode, file, dirname(file));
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

/** 🧫️ Seeds three faults and their sound neighbours into a crate that exists only in memory; a run whose resolver misses one, or reports more, judges nothing. */
function controls() {
  const dir = join(FROZEN, PLUGIN, "rustB-control");
  seeded.set(join(dir, "Cargo.toml"), '[package]\nname = "rustb-control"\nworkspace = "."\n[lib]\npath = "lib.rs"\n[workspace]\n');
  seeded.set(join(dir, "lib.rs"), [
    "mod shapes { pub struct RustbControlShape; }",
    "mod behind_glob { use super::*; fn f(_: RustbControlShape) {} }",
    "mod bridges { use super::*; pub fn rustb_control_kept() {} }",
    "pub use bridges::{rustb_control_kept, rustb_control_reexport};",
    "mod elsewhere { pub fn rustb_control_reexport() {} }",
    "mod open { macro_rules! made { () => {} } made!(); }",
    "use open as t;",
    "use std::mem::swap;",
    "mod derives { #[proc_macro_derive(RustbControlDerive)] pub fn derive() {} }",
    "use open::RustbControlDerive;",
    "fn call() { t::rustb_control_qualified(); rustb_control_kept(); swap(); std::process::abort(); }",
  ].join("\n"));
  own.push(dir);
  judge(dir);
  own.pop();
  const seen = [...faults].filter(([, file]) => file.startsWith(dir)).map(([message]) => message);
  const wanted = ["RustbControlShape", "rustb_control_reexport", "rustb_control_qualified"];
  const missed = wanted.filter((name) => !seen.some((message) => message.includes(name)));
  const stray = seen.filter((message) => !wanted.some((name) => message.includes(name)));
  for (const map of [faults, unjudged, hints]) for (const [key, value] of map) if ((value.file ?? value).startsWith(dir)) map.delete(key);
  if (!missed.length && !stray.length) return;
  console.error(["rustB-audit: a seeded control failed, so nothing is reported", ...missed.map((name) => `missed: ${name}`), ...stray.map((message) => `stray: ${message}`)].join("\n"));
  process.exit(3);
}

controls();
if (CONTROLS) {
  console.error("rustB-audit: controls passed");
  process.exit(0);
}
for (const dir of own) judge(dir);
const unread = new Set([...faults.values()].filter((file) => parse(file).rootNode.hasError()));
if (process.env.RUSTB_UNREAD) for (const file of unread) console.error("unread", short(file));
for (const [message, file] of [...faults].sort()) if (!unread.has(file) && (reported(file))) console.log(message);
for (const [hint, file] of [...hints].sort()) if (reported(file)) console.error(hint);
const open = [...unjudged.values()].filter(({ file }) => reported(file));
console.error(`not judged: ${open.filter(({ outside }) => !outside).length} names in our crates, ${open.filter(({ outside }) => outside).length} names of outside crates, ${unread.size} files with findings and parser errors; audited ${own.length} crates, ${closure.length} in closure, ${trees.size} files`);
