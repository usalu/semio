import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath, pathToFileURL } from "node:url";
import { stripTypeScriptTypes } from "node:module";
import { spawnSync } from "node:child_process";

const ticket = path.resolve(process.argv[2]);
const root = process.cwd();
const virtual = new Map();
const baselines = new Map();
const changes = [];
const abs = file => {
  const resolved = path.resolve(root, file instanceof URL ? fileURLToPath(file) : file);
  const local = path.relative(root, resolved);
  if (local === ".." || local.startsWith(".." + path.sep) || path.isAbsolute(local)) throw Error("path outside repository");
  return resolved;
};
const get = (file, encoding = "utf8") => {
  const absolute = abs(file);
  if (virtual.has(absolute)) return virtual.get(absolute);
  const actual = fs.readFileSync(absolute, encoding);
  if (!baselines.has(absolute)) baselines.set(absolute, actual);
  return actual;
};
const exists = file => virtual.has(abs(file)) || fs.existsSync(abs(file));
const put = (file, value, options) => {
  const absolute = abs(file);
  if (!baselines.has(absolute)) baselines.set(absolute, fs.existsSync(absolute) ? fs.readFileSync(absolute, "utf8") : null);
  if (options?.flag === "wx") assert.equal(exists(absolute), false, "new staged file already exists");
  virtual.set(absolute, String(value));
};
const access = file => {
  if (!exists(file)) throw Object.assign(Error("absent: " + file), { code: "ENOENT" });
};
const context = vm.createContext({
  console, Buffer, URL, TextEncoder, TextDecoder,
  process: Object.freeze({ argv: Object.freeze(["node", "patch", "--apply"]), cwd: () => root }),
});
async function evaluate(name) {
  const allowed = {
    "node:fs": { default: { readFileSync: get, writeFileSync: put, existsSync: exists }, readFileSync: get, writeFileSync: put, existsSync: exists },
    "node:fs/promises": { readFile: async (...args) => get(...args), writeFile: async (...args) => put(...args), access: async file => access(file), mkdir: async () => {} },
    "node:path": { default: path, join: path.join, dirname: path.dirname },
  };
  const entry = path.join(ticket, name);
  const before = new Map(virtual);
  const script = new vm.SourceTextModule(fs.readFileSync(entry, "utf8"), {
    context,
    identifier: entry,
    initializeImportMeta(meta) { meta.url = pathToFileURL(entry).href; },
  });
  await script.link(specifier => {
    const values = allowed[specifier];
    if (!values) throw Error("unsupported staged import: " + specifier);
    return new vm.SyntheticModule(Object.keys(values), function () {
      for (const [exportName, value] of Object.entries(values)) this.setExport(exportName, value);
    }, { context });
  });
  await script.evaluate();
  if (Object.hasOwn(script.namespace, "regeneratedFiles")) {
    for (const [file, { before, after }] of Object.entries(script.namespace.regeneratedFiles)) {
      if (typeof before !== "string" || typeof after !== "string" || before === after || get(file) !== before)
        throw Error("exported stage baseline or overlap: " + file);
      put(file, after);
    }
  }
  if (typeof script.namespace.fix === "function" && typeof script.namespace.path === "string") {
    const file = script.namespace.path;
    const before = get(file);
    const after = script.namespace.fix(before);
    if (typeof after !== "string" || before === after) throw Error("invalid exported fixture change: " + file);
    put(file, after);
  }
  const affected = [...virtual].filter(([key, value]) => before.get(key) !== value);
  if (affected.length === 0) throw Error("staged script produced no virtual change: " + name);
  changes.push({ name, files: affected.length });
}
function applyPatch(name) {
  const lines = fs.readFileSync(path.join(ticket, name), "utf8").replace(/\n$/, "").split("\n");
  const source = lines.shift()?.match(/^--- (?:a\/(.+)|(\/dev\/null))$/u);
  const target = lines.shift()?.match(/^\+\+\+ b\/(.+)$/u);
  if (!source || !target || source[1] && source[1] !== target[1]) throw Error("unsupported staged patch: " + name);
  const file = target[1];
  if (!source[1]) assert.equal(exists(file), false, "new staged Rust module already exists");
  const before = source[1] ? get(file).replace(/\n$/, "").split("\n") : [];
  const output = [];
  let sourceAt = 0;
  let index = 0;
  while (index < lines.length) {
    const header = lines[index++].match(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/u);
    if (!header) throw Error("unsupported hunk in " + name);
    const oldCount = Number(header[2] ?? "1");
    const newCount = Number(header[4] ?? "1");
    const oldAt = Number(header[1]) - (oldCount === 0 ? 0 : 1);
    assert.ok(oldAt >= sourceAt, "ordered staged hunks");
    output.push(...before.slice(sourceAt, oldAt));
    sourceAt = oldAt;
    let consumed = 0;
    let written = 0;
    while (index < lines.length && !lines[index].startsWith("@@ ")) {
      const row = lines[index++];
      const tag = row[0];
      if (tag !== "+" && tag !== "-" && tag !== " ") throw Error("unsupported patch line " + name);
      if (tag !== "+") { assert.equal(before[sourceAt++], row.slice(1), name + " original line"); consumed += 1; }
      if (tag !== "-") { output.push(row.slice(1)); written += 1; }
    }
    assert.equal(consumed, oldCount, name + " old line count");
    assert.equal(written, newCount, name + " new line count");
  }
  output.push(...before.slice(sourceAt));
  put(file, output.join("\n") + "\n");
  changes.push({ name, files: 1 });
}
const plan = [
  "SELECTED-MEDIA-RUST-WIRE-ANCHORS.mjs",
  "SELECTED-MEDIA-RUST-CONSTRUCTORS.mjs",
  "SELECTED-MEDIA-RUST-CORPUS.mjs",
  "SELECTED-MEDIA-FIXED-LANES-ANCHORS.mjs",
  "selected-media-wit-move-anchors.mjs",
  "SELECTED-MEDIA-V27-NEGATIVE-ANCHORS.mjs",
  "SELECTED-MEDIA-CHANNEL-V27-ANCHORS.mjs",
  "SELECTED-MEDIA-V27-REGISTERED-ANCHORS.mjs",
  "SELECTED-MEDIA-CUSTODY-TYPE.mjs",
  "SELECTED-MEDIA-SCHEDULER-FIXTURE-TYPE.mjs",
  "selected-media-reactor-anchors.mjs",
  "selected-media-result-anchors.mjs",
  "selected-media-paid-law-anchors.mjs",
  "selected-media-ts-anchors.mjs",
  "selected-media-handoff-anchors.mjs",
  "selected-media-actor-worker-anchors.mjs",
  "attachment-producer.staged.patch",
  "attachment-job.staged.patch",
  "attachment-factory.staged.patch",
  "pdf-save-absent-attachment.staged.patch",
  "pdf-selected-registration.anchors.mjs",
  "pdf-selected-action-work.staged.patch",
  "pdf-selected-action.anchors.mjs",
  ...process.argv.slice(3).filter(name => !["--parse", "--capture-wit", "--v27-fixtures", "--check-wit", "--capture-publication", "--check-ts", "--capture-scheduler"].includes(name)),
];
for (const name of plan) {
  if (name.endsWith(".patch")) applyPatch(name);
  else await evaluate(name);
}
if (process.argv.includes("--v27-fixtures")) {
  const name = "SELECTED-MEDIA-V27-DERIVATIONS.json";
  const fixtures = JSON.parse(fs.readFileSync(path.join(ticket, "🗑️generated", name), "utf8"));
  const entries = Object.entries(fixtures);
  assert.equal(entries.length, 13, "v27 fixture inventory");
  for (const [file, { before, after }] of entries) {
    assert.ok(typeof before === "string" && typeof after === "string" && before !== after, file);
    const current = get(file);
    if (baselines.get(abs(file)) !== before) throw Error("v27 fixture baseline changed: " + file);
    if (current === before) {
      put(file, after);
      continue;
    }
    let prefix = 0;
    while (prefix < before.length && prefix < after.length && before[prefix] === after[prefix]) prefix += 1;
    let suffix = 0;
    while (suffix < before.length - prefix && suffix < after.length - prefix
      && before[before.length - 1 - suffix] === after[after.length - 1 - suffix]) suffix += 1;
    const from = Math.max(0, prefix - 48);
    const until = Math.min(before.length, before.length - suffix + 48);
    const donor = before.slice(from, until);
    const replacement = after.slice(from, until + after.length - before.length);
    const at = current.indexOf(donor);
    if (at < 0 || current.lastIndexOf(donor) !== at) throw Error("v27 fixture overlaps another stage: " + file);
    put(file, current.slice(0, at) + replacement + current.slice(at + donor.length));
  }
  changes.push({ name, files: entries.length });
}
let rust = 0;
let structured = 0;
let typescript = 0;
const errors = [];
for (const [file, contents] of virtual) {
  if (file.endsWith(".json")) { JSON.parse(contents); structured += 1; }
  if (file.endsWith(".ts")) {
    try { stripTypeScriptTypes(contents, { mode: "transform" }); } catch (error) { errors.push(path.relative(root, file) + "\n" + error.message); }
    typescript += 1;
  }
  if (file.endsWith(".rs") && process.argv.includes("--parse")) {
    const checked = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "staged_selected_media", "--edition=2024", "-Zparse-crate-root-only=yes", "-"], { input: contents, encoding: "utf8" });
    if (checked.status !== 0) errors.push(path.relative(root, file) + "\n" + (checked.stderr || checked.error));
    rust += 1;
  }
}
for (const [file, baseline] of baselines) {
  const now = fs.existsSync(file) ? fs.readFileSync(file, "utf8") : null;
  if (now !== baseline) errors.push("source changed during preflight: " + path.relative(root, file));
}
console.log(JSON.stringify({ staged: changes.length, files: virtual.size, parsedRust: rust, parsedTypeScript: typescript, structured }));
if (errors.length) throw Error(errors.join("\n"));

if (process.argv.includes("--capture-wit")) {
  const [bridge] = [...virtual.values()].filter(source => source.includes("fn publish_wit_turn("));
  assert.ok(bridge, "prepared WIT bridge missing");
  fs.writeFileSync(path.join(ticket, "🗑️generated", "selected-wit-composed.rs"), bridge);
}

if (process.argv.includes("--check-wit")) {
  const packageDir = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema";
  const names = fs.readdirSync(packageDir).filter(name => name.endsWith(".wit")).sort();
  const declaration = "package semio:framework@1.0.0;";
  const definitions = names.map(name => {
    const source = virtual.get(abs(path.join(packageDir, name))) ?? get(path.join(packageDir, name));
    if (source.split(declaration).length !== 2) throw Error("unexpected WIT package declaration: " + name);
    return source.replace(declaration, "");
  });
  const witSource = [declaration, ...definitions].join("\n");
  const { componentEmbed, componentNew, componentWit, transpile } = await import("@bytecodealliance/jco");
  const core = await componentEmbed({ witSource, world: "actor", dummy: true });
  const component = await componentNew(core);
  const reopened = await componentWit(component);
  assert.match(reopened, /export semio:framework\/reactor@1\.0\.0;/u);
  const generated = await transpile(component, { name: "selected-wit-probe", instantiation: "async", asyncMode: "jspi", wasiShim: false });
  const types = Object.entries(generated.files).find(([name]) => name.endsWith("semio-framework-effects.d.ts"));
  const bridge = Object.entries(generated.files).find(([name]) => name.endsWith("/selected-wit-probe.js") || name === "selected-wit-probe.js");
  if (!bridge) throw Error("missing generated JS binding");
  fs.writeFileSync(path.join(ticket,"🗑️generated","selected-wit-transpile.js"),bridge[1]);
  if (!types) throw Error("missing generated effects declarations");
  const effects = new TextDecoder().decode(types[1]);
  if (!effects.includes("download-selected-media-export") || !/interface SelectedMediaRevision\s*\{\s*first: bigint,\s*second: bigint,\s*third: bigint,\s*fourth: bigint,\s*\}/u.test(effects)) throw Error("selected effect or fixed lanes differ: " + effects.split("\n").filter(line => /selected.media|first:|second:|third:|fourth:/i.test(line)).slice(0,20).join("\n"));
  const baselineSource = [declaration,...names.map(name => get(path.join(packageDir,name)).replace(declaration,""))].join("\n");
  const baselineCore = await componentEmbed({ witSource: baselineSource, world: "actor", dummy: true });
  const baseline = await transpile(await componentNew(baselineCore), { name: "selected-wit-probe", instantiation: "async", asyncMode: "jspi", wasiShim: false });
  function stride(bytes, tag) {
    const rows = new TextDecoder().decode(bytes).split("\n");
    const start = rows.findLastIndex(row => row.includes("tag: '" + tag + "'"));
    if (start < 0) throw Error("missing generated effect tag: " + tag);
    const indentation = rows[start].match(/^\s*/u)[0].length;
    for (let index = start; index >= 0; index -= 1) {
      const match = rows[index].match(/^(\s*)const base = base\d+ \+ i \* (\d+);/u);
      if (match && match[1].length < indentation - 4) return Number(match[2]);
    }
    throw Error("could not locate effect list stride: " + tag);
  }
  const ordinaryStride = stride(baseline.files[bridge[0]], "download-media-export");
  const selectedStride = stride(bridge[1], "download-selected-media-export");
  assert.equal(selectedStride, ordinaryStride, "canonical effect list entry size changed");
  console.log(JSON.stringify({ validatedWitFiles: names.length, dummyComponentBytes: component.length, generatedFiles: Object.keys(generated.files).length, ordinaryStride, selectedStride }));
}

if (process.argv.includes("--capture-publication")) {
  const sources = [...virtual.values()].filter(source => source.includes("fn publish_turn_result<"));
  assert.equal(sources.length, 1, "prepared publication seam");
  fs.writeFileSync(path.join(ticket, "🗑️generated", "selected-publication-composed.rs"), sources[0]);
}

if (process.argv.includes("--check-ts")) {
  const { default: ts } = await import("typescript");
  const config = ts.readConfigFile(path.join(root,"tsconfig.json"),ts.sys.readFile);
  if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText," "));
  const converted = ts.convertCompilerOptionsFromJson(config.config.compilerOptions,root);
  if (converted.errors.length) throw Error(converted.errors.map(fault=>ts.flattenDiagnosticMessageText(fault.messageText," ")).join("\n"));
  const files = [...virtual.keys()].filter(file => /\.tsx?$/u.test(file));
  function diagnostics(staged) {
    const host = ts.createCompilerHost(converted.options);
    if (staged) {
      const read = host.readFile.bind(host);
      const exists = host.fileExists.bind(host);
      const source = host.getSourceFile.bind(host);
      host.fileExists = name => virtual.has(path.resolve(name)) || exists(name);
      host.readFile = name => virtual.get(path.resolve(name)) ?? read(name);
      host.getSourceFile = (name,version,onError,force) => {
        const input = virtual.get(path.resolve(name));
        return input === undefined ? source(name,version,onError,force) : ts.createSourceFile(name,input,version,true);
      };
    }
    const selected = staged ? files : files.filter(file=>fs.existsSync(file));
    const program = ts.createProgram(selected,converted.options,host);
    const checked = new Set(selected);
    return ts.getPreEmitDiagnostics(program).filter(fault=>fault.file && checked.has(path.resolve(fault.file.fileName))).map(fault=>{
      const name = path.relative(root,fault.file.fileName);
      const message = ts.flattenDiagnosticMessageText(fault.messageText," ");
      const line = fault.file.getLineAndCharacterOfPosition(fault.start ?? 0).line + 1;
      return { key: name + "\0" + fault.code + "\0" + message, name, line, code:fault.code, message };
    });
  }
  const baseline = diagnostics(false);
  if (typeof global.gc === "function") global.gc();
  const staged = diagnostics(true);
  const known = new Set(baseline.map(fault=>fault.key));
  const introduced = staged.filter(fault=>!known.has(fault.key));
  console.log(JSON.stringify({ stagedTypeScriptRoots:files.length, baselineDiagnostics:baseline.length, stagedDiagnostics:staged.length, introducedDiagnostics:introduced.length }));
  if (introduced.length) throw Error(introduced.slice(0,20).map(({name,line,code,message}) => name + ":" + line + " TS" + code + " " + message).join("\n"));
}

if (process.argv.includes("--capture-scheduler")) {
  const sources = [...virtual.entries()].filter(([file])=>file.includes("📥️commit-witness/🛑️scheduler/"));
  assert.equal(sources.length, 2, "staged witness scheduler and test");
  const directory = path.join(ticket,"🗑️generated","witness-scheduler");
  fs.mkdirSync(directory,{recursive:true});
  for (const [file,input] of sources) {
    const test = file.endsWith(".test.ts");
    const transformed = stripTypeScriptTypes(input,{mode:"transform"});
    const source = test ? transformed.replace('from "../🟦️.ts"','from "./scheduler.mjs"') : transformed;
    if (test && source === transformed) throw Error("witness scheduler test import anchor missing");
    fs.writeFileSync(path.join(directory,test ? "scheduler.test.js" : "scheduler.mjs"),source);
  }
}
