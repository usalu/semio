import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve,relative } from "node:path";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { isRepoErrorV1, renderRepoErrorV1 } from "../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import { readRustSourceClosureV1, rustCfgMatchesV1, selectRustSourceV1 } from "../🟦️.ts";
import { hermeticRustV1 } from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
const hermeticRust = hermeticRustV1();

const corpus = JSON.parse(readFileSync(join(import.meta.dir, "🧫️fixtures/🔣️.json"), "utf8")) as { refusals: { name: string; source: string; key: string; values: Record<string, string | number> }[]; cases: { name: string; cfg: string[]; source: string; expected: string; oracle?: boolean }[]; closures:{name:string;cfg:string[];entry:string;files:Record<string,string>;expected:{path:string;kind:"source"|"embedded"}[]}[] };
const normalize = (source: string) => source.replace(/\s+/gu, " ").trim();
test("portable cfg source corpus is closed and validated by Ajv", () => {
  const validate = new Ajv().compile(JSON.parse(readFileSync(join(import.meta.dir, "🧫️fixtures/schema.json"), "utf8")));
  expect(validate(corpus), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...corpus, hidden: true })).toBe(false);
});
for (const row of corpus.cases) test(row.name, () => expect(normalize(selectRustSourceV1(row.source, row.cfg, row.name))).toBe(row.expected));
test("malformed conditional expressions fail closed", () => {
  for (const condition of ["not(test, unix)", "feature", "all(test", "feature = 42"]) expect(() => selectRustSourceV1(`#[cfg(${condition})] mod unsafe_mount;`, [], "mount.rs")).toThrow();
});
test("a cfg-false attribute with nothing to own fails closed", () => {
  for (const source of ["fn f() { #[cfg(test)] }", "struct S { a: u8, #[cfg(test)] }", "#[cfg(test)]"]) expect(() => selectRustSourceV1(source, [], "owned.rs")).toThrow("source.cfg-owned-item");
});
const expand = (directory: string, source: string, cfg: string[]) => {
  const file = join(directory, "oracle.rs"), flags = cfg.flatMap(value => ["--cfg", value.includes("=") ? value.replace(/=(.*)$/u, '="$1"') : value]);
  writeFileSync(file, source);
  const run = spawnSync(hermeticRust.rustc, ["-Zunpretty=expanded", "--edition", "2021", "--crate-type", "lib", "--crate-name", "oracle", "-Awarnings", ...flags, file], { encoding: "utf8", env: { ...hermeticRust.environment, RUSTC_BOOTSTRAP: "1" } });
  if (run.status !== 0) throw Error(`rustc rejected ${JSON.stringify(source)}: ${run.stderr}`);
  return run.stdout;
};
test("independent rustc cfg expansion agrees with the selected source of every oracle vector", () => {
  const directory = mkdtempSync(join(tmpdir(), "rust-cfg-oracle-"));
  try {
    const rows = corpus.cases.filter(row => row.oracle);
    expect(rows.length).toBeGreaterThanOrEqual(20);
    for (const row of rows) expect(expand(directory, selectRustSourceV1(row.source, row.cfg, row.name), []), row.name).toBe(expand(directory, row.source, row.cfg));
  } finally { rmSync(directory, { recursive: true, force: true }); }
}, 120_000);
test("independent SQLite Boolean evaluation agrees with nested cfg predicates", () => {
  const database = new Database(":memory:");
  try {
    for (const cfg of [[], ["test"], ["unix"], ["unix", "feature=engine"], ["target_env=p2"]]) {
      const row = database.query("SELECT (?1 AND NOT ?2) OR ?3 AS selected").get(Number(cfg.includes("unix")), Number(cfg.includes("feature=engine")), Number(cfg.includes("target_env=p2"))) as { selected: number };
      expect(rustCfgMatchesV1('any(all(unix, not(feature = "engine")), target_env = "p2")', cfg)).toBe(Boolean(row.selected));
    }
  } finally { database.close(); }
});
test("production source DAG selects cfg mounts, excludes tests and includes external module sources", async () => {
  const root = resolve("virtual-workspace");
  const fixture = new Map<string, string>([
    [join(root, "package/lib.rs"), '#[cfg(test)] mod tests; #[path="../shared/leaf.rs"] mod leaf; mod inline { #[cfg(feature="engine")] mod engine; }'],
    [join(root, "shared/leaf.rs"), 'include_str!("vocabulary.json"); pub struct Leaf;'],
    [join(root, "shared/vocabulary.json"), '{"version":1}'],
    [join(root, "package/inline/engine.rs"), "pub struct Engine;"],
    [join(root, "package/tests.rs"), "this source must never be parsed"],
  ]);
  const read = async (path: string) => fixture.has(path) ? new TextEncoder().encode(fixture.get(path)!) : null;
  const portable = await readRustSourceClosureV1(["package/lib.rs"], root, [], read);
  const engine = await readRustSourceClosureV1(["package/lib.rs"], root, ["feature=engine"], read);
  expect(portable.map(row => row.path)).toEqual(["package/lib.rs", "shared/leaf.rs", "shared/vocabulary.json"]);
  expect(engine.map(row => row.path)).toContain("package/inline/engine.rs");
  expect(portable.every(row => /^[a-f0-9]{64}$/u.test(row.digest))).toBe(true);
  expect(portable.find(row => row.path.endsWith("vocabulary.json"))!.kind).toBe("embedded");
  await expect(readRustSourceClosureV1(["package/lib.rs"], join(root, "package"), [], read)).rejects.toThrow();
});
test("a unit owns manifest-relative inputs and the token output it emits, while OUT_DIR and unowned closures stay refused", async () => {
  const root = resolve("virtual-owner"), bytes = new Uint8Array([0, 159, 146, 150, 10, 10]);
  const fixture = new Map<string, string | Uint8Array>([
    [join(root, "crate/src/lib.rs"), 'pub mod lifetime { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../shared/lifetime.rs")); } pub static ICC: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/profile.icc"));'],
    [join(root, "shared/lifetime.rs"), "pub struct Lifetime;\npub fn live() {}"],
    [join(root, "assets/profile.icc"), bytes],
    [join(root, "derive/lib.rs"), 'use quote::quote; pub fn expand(path: &str) -> proc_macro2::TokenStream { quote! { const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #path)); } }'],
    [join(root, "generated/lib.rs"), 'include!(concat!(env!("OUT_DIR"), "/bindings.rs"));'],
  ]);
  const read = async (path: string) => { const value = fixture.get(path); return value === undefined ? null : typeof value === "string" ? new TextEncoder().encode(value) : value; };
  const emitted: string[] = [], owner = (directory: string) => ({ manifestDirectory: join(root, directory), generated: (file: string, output: { inputs: readonly { kind: string }[] }) => emitted.push(file + ":" + output.inputs.map(input => input.kind).join(",")) });
  const owned = await readRustSourceClosureV1(["crate/src/lib.rs"], root, [], read, owner("crate"));
  expect(owned.map(row => [row.path, row.kind, row.activeLines])).toEqual([["assets/profile.icc", "embedded", 0], ["crate/src/lib.rs", "source", 1], ["shared/lifetime.rs", "source", 2]]);
  expect(owned.find(row => row.kind === "embedded")!.bytes).toBe(bytes.byteLength);
  await expect(readRustSourceClosureV1(["crate/src/lib.rs"], root, [], read)).rejects.toThrow("source.generated-needs-compiler");
  expect((await readRustSourceClosureV1(["derive/lib.rs"], root, [], read, owner("derive"))).map(row => row.path)).toEqual(["derive/lib.rs"]);
  expect(emitted).toEqual(["derive/lib.rs:include_str"]);
  await expect(readRustSourceClosureV1(["derive/lib.rs"], root, [], read)).rejects.toThrow("explicit generated-input observer");
  await expect(readRustSourceClosureV1(["generated/lib.rs"], root, [], read, owner("generated"))).rejects.toThrow("source.generated-needs-compiler");
  const pending: string[] = [];
  const compilerOwner = { ...owner("generated"), compilerGenerated: (path: string) => pending.push(path) };
  expect((await readRustSourceClosureV1(["generated/lib.rs"], root, [], read, compilerOwner)).map(row => row.path)).toEqual(["generated/lib.rs"]);
  expect(pending).toEqual(["bindings.rs"]);
  fixture.set(join(root,"generated/lib.rs"), 'include!(concat!(env!("OUT_DIR"), "/../foreign.rs"));');
  await expect(readRustSourceClosureV1(["generated/lib.rs"], root, [], read, compilerOwner)).rejects.toThrow("Unsupported Rust compile expression");
});

for(const row of corpus.closures)test(row.name,async()=>{
 const root=resolve("virtual-source-role"),read=async(path:string)=>{const local=relative(root,path).replaceAll("\\","/");return Object.hasOwn(row.files,local)?new TextEncoder().encode(row.files[local]!):null;},inputs=await readRustSourceClosureV1([row.entry],root,row.cfg,read);
 expect(inputs.map(({path,kind})=>({path,kind}))).toEqual(row.expected);
 if(row.name==="inactive inner file Source")expect(inputs[0]!.activeLines).toBe(0);
});

test("shared engine registers its existing canonical slot implementation", () => {
  const fixture = JSON.parse(readFileSync(join(import.meta.dir, "🧫️fixtures/shared-engine.json"), "utf8")) as { engine: string; dependency: string; type: string; implementationModule: string; implementationPath: string };
  const validate = new Ajv().compile(JSON.parse(readFileSync(join(import.meta.dir, "🧫️fixtures/shared-engine.schema.json"), "utf8")));
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  let root = resolve(import.meta.dir);
  while (!existsSync(join(root, "🎓️teaching/Cargo.lock"))) { const parent = dirname(root); if (parent === root) throw Error("workspace root missing"); root = parent; }
  const engine = join(root, fixture.engine);
  const manifest = Bun.TOML.parse(readFileSync(join(engine, "Cargo.toml"), "utf8")) as { dependencies: Record<string, { path: string }> };
  const dependency = manifest.dependencies[fixture.dependency];
  expect(dependency).toBeDefined();
  const source = readFileSync(join(engine, "🦀️.rs"), "utf8");
  expect(source).toContain(`pub use ${fixture.dependency.replaceAll("-", "_")}::${fixture.type};`);
  const packageRoot = resolve(engine, dependency.path);
  const packageManifest = Bun.TOML.parse(readFileSync(join(packageRoot, "Cargo.toml"), "utf8")) as { package: { name: string }; lib: { path: string } };
  expect(packageManifest.package.name).toBe(fixture.dependency);
  const facadePath = resolve(packageRoot, packageManifest.lib.path), facade = readFileSync(facadePath, "utf8");
  expect(facade).toContain(`#[path="${fixture.implementationPath}"]mod ${fixture.implementationModule};`);
  expect(facade).toContain(`pub use ${fixture.implementationModule}::${fixture.type};`);
  expect(readFileSync(resolve(dirname(facadePath), fixture.implementationPath), "utf8")).toContain(`pub struct ${fixture.type}<`);
});

test("source refusals name file, line and column in both languages and agree with rustc", () => {
  const directory = mkdtempSync(join(tmpdir(), "rust-delimiter-oracle-"));
  try {
    for (const row of corpus.refusals) {
      let refusal: unknown;
      try { selectRustSourceV1(row.source, [], "unit.rs"); } catch (error) { refusal = error; }
      expect(isRepoErrorV1(refusal), row.name).toBe(true);
      const error = refusal as { key: string; values: Record<string, string | number> };
      expect(error.key, row.name).toBe(row.key);
      expect(error.values, row.name).toEqual(row.values);
      for (const language of ["en", "de"]) expect(renderRepoErrorV1(error, language), row.name).toContain(`unit.rs:${row.values.line}:${row.values.column}`);
      const file = join(directory, "unit.rs");
      writeFileSync(file, row.source);
      const run = spawnSync(hermeticRust.rustc, ["-Zunpretty=normal", "--edition", "2021", file], { encoding: "utf8", env: { ...hermeticRust.environment, RUSTC_BOOTSTRAP: "1" } });
      expect(run.status, row.name).not.toBe(0);
      if (error.key.endsWith("unexpected")) { expect(run.stderr, row.name).toContain(`unit.rs:${row.values.line}:${row.values.column}`); continue; }
      const lines = run.stderr.split("\n"), label = lines.findIndex(text => /^\s*\|.*unclosed delimiter/u.test(text)), marker = /[-^] unclosed/u.test(lines[label]!) ? lines[label]! : lines[label - 2]!;
      expect<unknown>(marker.search(/[-^]/u) - marker.indexOf("| ") - 1, row.name).toBe(row.values.column);
    }
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test("a module file that vanishes while its parent is rewritten is a concurrent edit, while a parent that still names it stays a missing input", async () => {
  const root = resolve("virtual-churn");
  const fixture = new Map<string, string>([[join(root, "package/lib.rs"), "#[path=\"moved.rs\"] mod moved; include_str!(\"gone.json\");"]]);
  const read = async (path: string) => fixture.has(path) ? new TextEncoder().encode(fixture.get(path)!) : null;
  const missing = await readRustSourceClosureV1(["package/lib.rs"], root, [], read).then(() => null, (error: unknown) => error);
  expect(isRepoErrorV1(missing) && missing.key).toMatch(/source.missing-input$/u);
  let reads = 0;
  const rewriting = async (path: string) => { if (path === join(root, "package/lib.rs") && reads++ > 0) return new TextEncoder().encode("mod renamed;"); return read(path); };
  const churn = await readRustSourceClosureV1(["package/lib.rs"], root, [], rewriting).then(() => null, (error: unknown) => error as Error);
  expect(churn?.name).toBe("ConcurrentEditErrorV1");
});

test("a generated include behind an inactive cfg item is not attested, one behind an active cfg is, and one inside a macro argument is always pending", async () => {
  const root = resolve("virtual-gated"), include = 'validators!(Policy => include_str!(concat!(env!("OUT_DIR"), "/Policy.json")));';
  const sources = new Map<string, string>([
    [join(root, "gated/lib.rs"), `#[cfg(any(test, feature = "validation"))]\n${include}`],
    [join(root, "open/lib.rs"), include],
  ]);
  const read = async (path: string) => { const value = sources.get(path); return value === undefined ? null : new TextEncoder().encode(value); };
  const pendingFor = async (entry: string, cfg: string[]) => {
    const pending: string[] = [];
    await readRustSourceClosureV1([entry], root, cfg, read, { manifestDirectory: join(root, dirname(entry)), generated: () => undefined, compilerGenerated: (path: string) => pending.push(path) });
    return pending;
  };
  expect(await pendingFor("gated/lib.rs", [])).toEqual([]);
  expect(await pendingFor("gated/lib.rs", ["feature=validation"])).toEqual(["Policy.json"]);
  expect(await pendingFor("open/lib.rs", [])).toEqual(["Policy.json"]);
});
