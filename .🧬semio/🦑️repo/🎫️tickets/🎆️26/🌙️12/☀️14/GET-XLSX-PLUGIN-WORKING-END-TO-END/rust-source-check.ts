import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const read = (path: string) => Bun.file(path).arrayBuffer().then(buffer => new Uint8Array(buffer), () => null);
const cfg = Bun.spawnSync(["rustc", "--print", "cfg"]).stdout.toString().split("\n").filter(Boolean);
const members: string[] = [], shared: Record<string, any> = {};
for (const workspace of [".", "🌎️hub", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"]) {
  const table = (Bun.TOML.parse(readFileSync(join(workspace, "Cargo.toml"), "utf8")) as any).workspace;
  for (const pattern of table.members as string[]) members.push(...[...new Bun.Glob(join(workspace, pattern, "Cargo.toml")).scanSync({ cwd: root, dot: true })]);
  for (const [name, value] of Object.entries(table.dependencies ?? {}) as [string, any][]) if (value?.path) shared[name] ??= { path: resolve(workspace, value.path) };
}
const manifests = new Map(members.map(path => [resolve(dirname(path)), Bun.TOML.parse(readFileSync(path, "utf8")) as any]));
const closure = (start: string) => {
  const seen = new Set<string>(), queue = [resolve(start)];
  for (let base; (base = queue.pop()); ) {
    const toml = manifests.get(base);
    if (!toml || seen.has(base)) continue;
    seen.add(base);
    const tables = [toml, ...Object.values(toml.target ?? {})] as any[];
    for (const table of tables) for (const kind of ["dependencies", "build-dependencies", ...(base === resolve(start) ? ["dev-dependencies"] : [])])
      for (const [name, value] of Object.entries(table[kind] ?? {}) as [string, any][]) {
        if (value?.path) queue.push(resolve(base, value.path));
        else if (value?.workspace && shared[name]?.path) queue.push(shared[name].path);
      }
  }
  return seen;
};
const scopes = { xlsx: closure("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust"), hub: closure("🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust"), repo: closure("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust") };
const entries = new Map<string, string>();
for (const [base, toml] of manifests) {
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
const required = process.argv.find(argument => argument.startsWith("--require="))?.slice(10);
if (required && faults.some(fault => fault.slice(1, fault.indexOf("]")).split(",").includes(required))) process.exit(3);
