/** 🧬️ Lists every dependency that a Cargo manifest inherits (`workspace = true`) but its workspace root does not declare, and every declared path without a manifest. Usage: bun check-workspace-inheritance.ts <repository root>. Exit 1 when something is missing. */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
const root = resolve(process.argv[2] ?? ".");
const files = new Bun.Glob("{🧰️framework,🌎️hub,✏️s}/**/Cargo.toml").scanSync({ cwd: root, dot: false, followSymlinks: false });
const parsed = new Map<string, any>();
const read = (file: string) => { if (!parsed.has(file)) { let value: any = null; try { value = Bun.TOML.parse(readFileSync(file, "utf8")); } catch (error) { console.log("UNREADABLE", relative(root, file), String(error).slice(0, 120)); } parsed.set(file, value); } return parsed.get(file); };
const rootOf = (file: string) => { for (let folder = dirname(file); folder.startsWith(root); folder = dirname(folder)) { const candidate = join(folder, "Cargo.toml"); if (existsSync(candidate) && read(candidate)?.workspace) return candidate; } return null; };
const missing = new Map<string, Set<string>>();
let count = 0;
for (const file of files) {
  if (file.includes("node_modules") || file.includes("/target/")) continue;
  const path = join(root, file), manifest = read(path); if (!manifest?.package) continue; count++;
  const owner = typeof manifest.package.workspace === "string" ? join(resolve(dirname(path), manifest.package.workspace), "Cargo.toml") : rootOf(path); const declared = owner ? read(owner).workspace.dependencies ?? {} : {};
  const tables = [manifest, ...Object.values(manifest.target ?? {})] as any[];
  for (const table of tables) for (const kind of ["dependencies", "dev-dependencies", "build-dependencies"]) for (const [name, value] of Object.entries(table[kind] ?? {}) as [string, any][]) {
    if (value?.workspace && !(name in declared)) { const key = `${owner ? relative(root, owner) : "NO ROOT"} lacks ${name}`; (missing.get(key) ?? missing.set(key, new Set()).get(key)!).add(relative(root, path)); }
    if (value?.path && !existsSync(resolve(dirname(path), value.path, "Cargo.toml"))) { const key = `path of ${name} has no manifest`; (missing.get(key) ?? missing.set(key, new Set()).get(key)!).add(relative(root, path)); }
  }
}
for (const [key, users] of missing) console.log(key, "\n   used by", [...users].slice(0, 3).join("\n           "));
console.log(`${count} packages, ${missing.size} missing`);
process.exit(missing.size ? 1 : 0);
