/** 🧭️ Runs the compiler admission's own source closure over every entry of the local packages the BIM component and the descriptor emitter depend on in one snapshot, without compiling.
 * usage: repo tools exec --light bun -- <this file> <snapshot-root> */
import {existsSync, readFileSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {dirname, join, normalize, resolve} from "node:path";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {limitsCfgSetsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root = resolve(process.argv[2]!);
const toml = (path: string): any => Bun.TOML.parse(readFileSync(join(root, path), "utf8"));
const manifests = new Map<string, {path: string; document: any}[]>();
for (const row of readFileSync(join(root, ".snapshot.rows"), "utf8").split("\n")) {
  const path = row.split("\t")[1] ?? "";
  if (!path.endsWith("Cargo.toml")) continue;
  let document: any;
  try {document = toml(path);} catch {continue;}
  if (document.package) manifests.set(document.package.name, [...manifests.get(document.package.name) ?? [], {path, document}]);
}
const emitter = toml("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml").package.name;
const units = new Map<string, any>();
for (const [lock, start] of [["🌎️hub/Cargo.lock", "semio-hub-bim-component"], ["Cargo.lock", emitter]] as const) {
  const depends = new Map<string, string[]>();
  for (const row of toml(lock).package) depends.set(row.name, [...depends.get(row.name) ?? [], ...(row.dependencies ?? []).map((name: string) => name.split(" ")[0]!)]);
  const todo = [start], seen = new Set<string>();
  while (todo.length) {
    const name = todo.pop()!;
    if (seen.has(name)) continue;
    seen.add(name);
    todo.push(...depends.get(name) ?? []);
  }
  console.log(`[closure] ${start}: ${seen.size} packages, ${[...seen].filter(name => manifests.has(name)).length} local`);
  for (const name of seen) for (const {path, document} of manifests.get(name) ?? []) units.set(path, document);
}
let failures = 0, checked = 0;
for (const [manifest, document] of units) {
  const base = dirname(manifest), entries: string[] = [];
  const library = normalize(join(base, document.lib?.path ?? "src/lib.rs"));
  if (document.lib || existsSync(join(root, library))) entries.push(library);
  const build = document.package.build ?? (existsSync(join(root, base, "build.rs")) ? "build.rs" : undefined);
  if (build) entries.push(normalize(join(base, build)));
  for (const binary of document.bin ?? []) if (binary.path) entries.push(normalize(join(base, binary.path)));
  for (const entry of entries) for (const set of limitsCfgSetsV1(Object.keys(document.features ?? {}))) {
    checked++;
    try {
      await readRustSourceClosureV1([resolve(root, entry)], root, set.cfg, path => readFile(path).catch(() => null), {manifestDirectory: resolve(root, base), generated: () => undefined, compilerGenerated: () => undefined});
    } catch (error) {
      failures++;
      console.log(`[closure] ${set.name} ${entry}: ${String((error as Error).message).slice(0, 400)}`);
    }
  }
}
console.log(`[closure] ${units.size} packages, ${checked} closures, ${failures} failure(s)`);
