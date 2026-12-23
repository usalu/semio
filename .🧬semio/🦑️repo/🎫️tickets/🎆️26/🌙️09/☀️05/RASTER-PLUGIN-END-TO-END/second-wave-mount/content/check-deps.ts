import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";
process.chdir("/private/tmp/r5");
const RASTER = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster";
const cache = new Map<string, any>();
const load = (p: string): any => cache.get(p) ?? (cache.set(p, Bun.TOML.parse(readFileSync(p, "utf8"))), cache.get(p));
const workspaceOf = (manifest: string, m: any): string => {
  if (m.package.workspace) return normalize(join(dirname(manifest), m.package.workspace, "Cargo.toml"));
  for (let d = dirname(dirname(manifest)); ; d = dirname(d)) {
    const c = join(d, "Cargo.toml");
    if (existsSync(c) && load(c).workspace) return c;
    if (d === ".") return "Cargo.toml";
  }
};
export function check(manifest: string) {
  const m = load(manifest), w = workspaceOf(manifest, m), ws = load(w).workspace;
  const out = new Map<string, { dev: boolean; name: string; path?: string }>();
  const tables: [boolean, any][] = [[false, m.dependencies], [true, m["dev-dependencies"]], ...Object.values<any>(m.target ?? {}).map((t) => [false, t.dependencies] as [boolean, any])];
  for (const [dev, table] of tables) for (let [key, v] of Object.entries<any>(table ?? {})) {
    let base = dirname(manifest);
    if (v?.workspace) {
      v = ws.dependencies?.[key];
      if (v === undefined) { console.log("MISSING workspace dep", key, "for", manifest, "in", w); continue; }
      base = dirname(w);
    }
    let name = v?.package ?? key, path: string | undefined;
    if (v?.path) {
      path = normalize(join(base, v.path, "Cargo.toml"));
      if (!existsSync(path)) { console.log("MISSING path", path, "for", manifest); continue; }
      name = load(path).package.name;
    }
    if (!out.has(name) || !dev) out.set(name, { dev, name, path });
  }
  return { m, w, out };
}
if (import.meta.main) {
  let n = 0;
  for (const [root, base] of [[join(RASTER, "Cargo.toml"), RASTER], ["Cargo.toml", "."], ["🧰️framework/Cargo.toml", "🧰️framework"]]) for (const member of load(root!).workspace.members) {
    if (member.includes("*")) continue;
    const p = join(base!, member, "Cargo.toml");
    if (!existsSync(p)) { console.log("MISSING member", p); continue; }
    try { check(p); n++; } catch (error) { console.log("ERROR", p, String(error)); }
  }
  console.log("checked", n);
}
