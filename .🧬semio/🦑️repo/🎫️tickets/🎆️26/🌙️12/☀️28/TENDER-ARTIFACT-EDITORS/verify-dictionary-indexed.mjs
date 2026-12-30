import assert from "node:assert/strict";
import { readFileSync, writeFileSync, readdirSync, existsSync, mkdirSync, symlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { basename, dirname, join, resolve } from "node:path";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const out = join(ticket, "🗑️generated", "dictionary-indexed");
const deps = join(out, "deps");
mkdirSync(deps, { recursive: true });
const log = readFileSync(join(ticket, "🗑️generated/tender-native-site-current-retry.log"), "utf8");
const artifacts = log.split("\n").filter(s => s.startsWith('{"reason":"compiler-artifact"')).map(s => JSON.parse(s));
function artifact(name) {
  const found = artifacts.find(e => e.target.name === name && e.filenames.some(f => f.endsWith(".rlib") && existsSync(f)));
  assert.ok(found, `missing recorded rlib: ${name}`);
  return found.filenames.find(f => f.endsWith(".rlib") && existsSync(f));
}
const receiver = artifact("semio_framework_pack_json_output_receiving");
const build = resolve(dirname(receiver), "../../..");
const available = new Map();
for (const rel of readdirSync(build, { recursive: true })) {
  const meta = rel.endsWith(".rmeta.semio-deps"), macro = rel.endsWith(".dylib.semio-iface");
  if (!meta && !macro) continue;
  const path = join(build, rel), object = meta ? path.replace(/\.rmeta\.semio-deps$/, ".rlib") : path.replace(/\.semio-iface$/, "");
  if (!existsSync(object)) continue;
  const identity = basename(object, meta ? ".rlib" : ".dylib").slice(3);
  available.set(identity + ":" + JSON.parse(readFileSync(path, "utf8")).svh, object);
}
const closure = new Map();
for (const file of [receiver, artifact("semio_framework_job_worker"), artifact("semio_framework_job_worker_authority")]) {
  for (const [identity, hash] of JSON.parse(readFileSync(file.replace(/\.rlib$/, ".rmeta.semio-deps"), "utf8")).dependencies) {
    if (closure.has(identity)) assert.equal(closure.get(identity), hash, `incompatible ${identity}`);
    closure.set(identity, hash);
  }
}
for (const [identity, hash] of closure) {
  const file = available.get(identity + ":" + hash);
  const sysroot = new Set(["std", "core", "alloc", "compiler_builtins", "libc", "rustc_std_workspace_core", "unwind", "miniz_oxide", "adler2", "hashbrown", "rustc_std_workspace_alloc", "std_detect", "rustc_demangle", "cfg_if", "addr2line", "gimli", "object", "memchr", "panic_unwind"]);
  if (!file && sysroot.has(identity.split("-")[0])) continue;
  assert.ok(file, `missing exact SVH ${identity}:${hash}`);
  const link = join(deps, basename(file));
  if (!existsSync(link)) symlinkSync(file, link);
  if (file.endsWith(".rlib")) {
    const meta = file.replace(/\.rlib$/, ".rmeta"), metaLink = link.replace(/\.rlib$/, ".rmeta");
    if (!existsSync(metaLink)) symlinkSync(meta, metaLink);
  }
}
function dep(name) {
  const matches = [...closure].filter(([identity]) => identity.split("-")[0] === name);
  assert.equal(matches.length, 1, `ambiguous dependency ${name}`);
  const file = available.get(matches[0][0] + ":" + matches[0][1]);
  return join(deps, basename(file)).replace(/\.rlib$/, ".rmeta");
}
const rustc = process.env.TENDER_TEST_RUSTC ?? join(homedir(), ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const common = ["--edition=2021", "-C", "opt-level=0", "-C", "debuginfo=0", "-L", "dependency=" + deps];
function run(args) { const result = spawnSync(rustc, [...common, ...args], { stdio: "inherit", timeout: 120000 }); if (result.error) throw result.error; assert.equal(result.status, 0); }
function externs(pairs) { return pairs.flatMap(([n, p]) => ["--extern", n + "=" + p]); }
const dictionary = join(root, "🧰️framework/🔨️modules/🌱️value/🧾️dictionary/🦀️.rs");
const names = ["semio_framework_value_persistent", "semio_framework_value", "semio_framework_value_native_owned", "semio_framework_dsl_record", "semio_framework_dsl_record_derive", "semio_framework_pack_json", "serde", "serde_json"];
const macro = artifacts.find(event => event.target.name === "semio_framework_dsl_record_derive").filenames.find(file => file.endsWith(".dylib") && existsSync(file));
const macroLink = join(deps, basename(macro));
if (!existsSync(macroLink)) symlinkSync(macro, macroLink);
const pairs = names.map(name => [name, name === "semio_framework_dsl_record_derive" ? macroLink : dep(name)]).flatMap(([name, path]) => path.endsWith(".rmeta") ? [[name, path], [name, path.replace(/\.rmeta$/, ".rlib")]] : [[name, path]]);
const library = join(out, "libsemio_framework_value_dictionary.rlib");
run(["--crate-name", "semio_framework_value_dictionary", "--crate-type=rlib", ...externs(pairs), dictionary, "-o", library]);
const contract = join(dirname(dictionary), "🧪️tests/indexed-text.rs");
const harness = join(out, "dictionary-tests.rs");
writeFileSync(harness, "use semio_framework_value_dictionary::QuestionDictionary;\n#[path = " + JSON.stringify(contract) + "]\nmod contract;\n");
const binary = join(out, "dictionary-tests");
run(["--test", ...externs([...pairs, ["semio_framework_value_dictionary", library]]), harness, "-o", binary]);
const result = spawnSync(binary, [], { stdio: "inherit", timeout: 60000, env: { ...process.env, RUST_MIN_STACK: String(32 * 1024 * 1024) } });
if (result.error) throw result.error;
assert.equal(result.status, 0);
