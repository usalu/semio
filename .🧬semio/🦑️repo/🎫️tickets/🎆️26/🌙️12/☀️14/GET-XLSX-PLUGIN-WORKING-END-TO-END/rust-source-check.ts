import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const option = (name: string) => process.argv.find(argument => argument.startsWith(name + "="))?.slice(name.length + 1);
const root = resolve(option("--source-root") ?? process.cwd());
const read = (path: string) => Bun.file(path).arrayBuffer().then(buffer => new Uint8Array(buffer), () => null);
const cfgFile = option("--cfg-file");
if (!cfgFile) throw Error("--cfg-file is required. Capture the pinned compiler's cfg through repo tools.");
const cfg = readFileSync(cfgFile, "utf8").split(/\r?\n/u).filter(line => /^[a-z_][a-z_0-9]*(?:="[^"]*")?$/u.test(line));
if (!cfg.some(line => line.startsWith("target_arch="))) throw Error("Pinned compiler cfg must identify its target architecture");
const members: string[] = [], shared: Record<string, any> = {};
for (const workspace of [".", "🌎️hub", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"]) {
  const table = (Bun.TOML.parse(readFileSync(join(root, workspace, "Cargo.toml"), "utf8")) as any).workspace;
  for (const pattern of table.members as string[]) members.push(...[...new Bun.Glob(join(workspace, pattern, "Cargo.toml")).scanSync({ cwd: root, dot: true })]);
  for (const [name, value] of Object.entries(table.dependencies ?? {}) as [string, any][]) if (value?.path) shared[name] ??= { path: resolve(root, workspace, value.path) };
}
const manifests = new Map(members.map(path => [resolve(root, dirname(path)), Bun.TOML.parse(readFileSync(resolve(root, path), "utf8")) as any]));
const closure = (start: string) => {
  const seen = new Set<string>(), queue = [resolve(root, start)];
  for (let base; (base = queue.pop()); ) {
    const toml = manifests.get(base);
    if (!toml || seen.has(base)) continue;
    seen.add(base);
    const tables = [toml, ...Object.values(toml.target ?? {})] as any[];
    for (const table of tables) for (const kind of ["dependencies", "build-dependencies", ...(base === resolve(root, start) ? ["dev-dependencies"] : [])])
      for (const [name, value] of Object.entries(table[kind] ?? {}) as [string, any][]) {
        if (value?.path) queue.push(resolve(base, value.path));
        else if (value?.workspace && shared[name]?.path) queue.push(shared[name].path);
      }
  }
  return seen;
};
const scopes = { xlsx: closure("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust"), hub: closure("🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust"), repo: closure("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust") };
const required = option("--require");
if (required !== undefined && !Object.hasOwn(scopes, required)) throw Error("Unknown Rust closure: " + required);
const selected = required ? scopes[required as keyof typeof scopes] : undefined;
if (selected?.size === 0) throw Error("Empty Rust closure: " + required);
const entries = new Map<string, string>();
for (const [base, toml] of manifests) {
  if (selected && !selected.has(base)) continue;
  for (const target of [toml.lib, ...(toml.bin ?? []), ...(toml.test ?? [])]) if (target?.path) entries.set(resolve(base, target.path), base);
  if (!toml.lib?.path) for (const path of ["src/lib.rs", "src/main.rs"]) if (await Bun.file(join(base, path)).exists()) entries.set(resolve(base, path), base);
}
const faults: string[] = [];
let done = 0;
for (const [entry, base] of entries) {
  try { await readRustSourceClosureV1([entry], root, process.argv.includes("--production") ? cfg : [...cfg, "test"], read, { manifestDirectory: base, generated: () => {}, compilerGenerated: () => {} }); }
  catch (error: any) { faults.push(`[${Object.entries(scopes).filter(([, set]) => set.has(base)).map(([name]) => name).join(",")}] ${String(error?.message ?? error)} <- ${entry}`.replaceAll(root + "/", "")); }
  if (++done % 200 === 0) console.error(`${done}/${entries.size}`);
}
console.log(`xlsx=${scopes.xlsx.size} hub=${scopes.hub.size} repo=${scopes.repo.size}`);
console.log(`members=${members.length} roots=${entries.size}`);
for (const fault of faults) console.log(fault);
if (required && faults.some(fault => fault.slice(1, fault.indexOf("]")).split(",").includes(required))) process.exit(3);
