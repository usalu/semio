import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
const root = process.cwd();
const lock = Bun.JSONC.parse(readFileSync(resolve(root, "bun.lock"), "utf8"));
const paths: Record<string, string[]> = {};
for (const [folder, workspace] of Object.entries(lock.workspaces) as [string, any][]) {
  if (!folder || !workspace.name) continue;
  try {
    const manifest = JSON.parse(readFileSync(resolve(root, folder, "package.json"), "utf8"));
    const exports = typeof manifest.exports === "string" ? { ".": manifest.exports } : manifest.exports ?? {};
    for (const [key, value] of Object.entries(exports)) {
      let target: any = value;
      if (target && typeof target === "object") target = target.import ?? target.default ?? target.types;
      if (typeof target === "string") paths[workspace.name + (key === "." ? "" : key.slice(1))] = [resolve(root, folder, target)];
    }
  } catch {}
}
const deps = resolve(import.meta.dir, "🗑️generated/cad-runtime/node_modules");
for (const name of ["ajv", "ajv-formats", "vitest", "typescript"]) paths[name] = [resolve(deps, name)];
writeFileSync(resolve(import.meta.dir, "🗑️generated/cad-runtime/tsconfig.json"), JSON.stringify({compilerOptions:{baseUrl:root,paths}}));
