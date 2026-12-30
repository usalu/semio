/** 🧮️ Prints the `park-units.py crates` expression of the lane's semio crates outside the normal and build dependency closure of the given root crates; prints nothing and fails when a root has no manifest or nothing is outside. Usage: bun outside-closure.ts <source root> <lane folder> <crate>... */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
const [root, lane, ...roots] = process.argv.slice(2) as [string, string, ...string[]];
const manifests = new Map<string, any>(), aliases = new Map<string, string>();
for (const file of new Bun.Glob("**/Cargo.toml").scanSync({ cwd: root, dot: true })) {
  let toml: any;
  try { toml = Bun.TOML.parse(readFileSync(join(root, file), "utf8")); } catch { continue; }
  if (toml.package?.name) manifests.set(toml.package.name, toml);
  for (const [key, value] of Object.entries<any>(toml.workspace?.dependencies ?? {})) if (value?.package) aliases.set(key, value.package);
}
if (roots.length === 0 || roots.some((name) => !manifests.has(name))) process.exit(1);
const seen = new Set<string>(), todo = [...roots];
while (todo.length) {
  const name = todo.pop()!;
  if (seen.has(name)) continue;
  seen.add(name);
  const toml = manifests.get(name);
  if (!toml) continue;
  for (const table of [toml, ...Object.values<any>(toml.target ?? {})].flatMap((row) => [row.dependencies, row["build-dependencies"]]))
    for (const [key, value] of Object.entries<any>(table ?? {})) todo.push(value?.package ?? (value?.workspace ? aliases.get(key) ?? key : key));
}
const outside = new Set<string>();
for (const branch of ["wasm32-wasip2/prototype/build", "prototype/build"])
  if (existsSync(join(lane, branch))) for (const crate of readdirSync(join(lane, branch))) if (crate.startsWith("semio") && !seen.has(crate)) outside.add(crate);
if (outside.size === 0) process.exit(1);
console.log("^(" + [...outside].sort().join("|") + ")$");
