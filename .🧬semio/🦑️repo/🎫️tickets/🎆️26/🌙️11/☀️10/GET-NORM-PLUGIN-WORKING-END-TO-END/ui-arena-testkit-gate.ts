import { Glob } from "bun";
import { dirname, resolve } from "node:path";
import { readFileSync } from "node:fs";
type Dep = { key: string; path: string; features: string[]; optional: boolean; defaults: boolean };
type Pkg = { name: string; dir: string; features: Record<string, string[]>; deps: Dep[]; bin: boolean };
const root = process.cwd(), manifests: string[] = [];
for (const top of ["🧰️framework", "✏️s", "🌎️hub"]) for (const f of new Glob("**/Cargo.toml").scanSync({ cwd: `${root}/${top}` })) if (!/node_modules|\.cache|target\//.test(f)) manifests.push(`${root}/${top}/${f}`);
const parsed = new Map<string, any>(), workspaces: [string, any][] = [];
for (const m of manifests) { try { const t: any = Bun.TOML.parse(readFileSync(m, "utf8")); parsed.set(m, t); if (t.workspace?.dependencies) workspaces.push([dirname(m), t.workspace.dependencies]); } catch {} }
const pkgs = new Map<string, Pkg>();
for (const [m, t] of parsed) {
  if (!t.package) continue;
  const dir = dirname(m), ws = workspaces.filter(([w]) => dir.startsWith(w)).sort((a, b) => b[0].length - a[0].length)[0];
  const tables = [t.dependencies, t["build-dependencies"], ...Object.values(t.target ?? {}).map((x: any) => x.dependencies)];
  const deps: Dep[] = [];
  for (const table of tables) for (const [key, raw] of Object.entries<any>(table ?? {})) {
    let d: any = typeof raw === "string" ? {} : raw, base = dir;
    if (d.workspace && ws) { const w: any = typeof ws[1][key] === "string" ? {} : ws[1][key] ?? {}; d = { ...w, ...d, features: [...(w.features ?? []), ...(d.features ?? [])] }; base = ws[0]; }
    if (d.path) deps.push({ key, path: resolve(base, d.path), features: d.features ?? [], optional: !!d.optional, defaults: d["default-features"] !== false });
  }
  pkgs.set(dir, { name: t.package.name, dir, features: t.features ?? {}, deps, bin: !!t.bin || (t.lib?.["crate-type"] ?? []).includes("cdylib") });
}
const TARGET = "semio-ui-contract-values";
function enabledFrom(start: Pkg): string[] | null {
  const on = new Map<string, Set<string>>(), why = new Map<string, string>(), queue: [string, string, string][] = [];
  const want = (dir: string, feature: string, from: string) => { const set = on.get(dir) ?? on.set(dir, new Set()).get(dir)!; if (!set.has(feature)) { set.add(feature); why.set(`${dir}#${feature}`, from); queue.push([dir, feature, from]); } };
  want(start.dir, "", ""); want(start.dir, "default", `${start.dir}#`);
  while (queue.length) {
    const [dir, feature] = queue.shift()!, p = pkgs.get(dir); if (!p) continue;
    const here = `${dir}#${feature}`;
    if (p.name === TARGET && feature === "testkit") { const chain: string[] = []; for (let k: string | undefined = here; k; k = why.get(k)) { const [d, f] = k.split("#"); chain.unshift(`${pkgs.get(d)?.name}[${f}]`); } return chain; }
    const activate = (dep: Dep, from: string) => { want(dep.path, "", from); if (dep.defaults) want(dep.path, "default", from); for (const f of dep.features) want(dep.path, f, from); };
    if (feature === "") { for (const d of p.deps) if (!d.optional) activate(d, here); continue; }
    for (const item of p.features[feature] ?? []) {
      if (item.startsWith("dep:")) { for (const d of p.deps) if (d.key === item.slice(4)) activate(d, here); }
      else if (item.includes("/")) { const [k, f] = item.split("/"); for (const d of p.deps) if (d.key === k.replace("?", "")) { if (!k.endsWith("?")) activate(d, here); want(d.path, f, here); } }
      else want(dir, item, here);
    }
    for (const d of p.deps) if (d.optional && d.key === feature) activate(d, here);
  }
  return null;
}
const all = [...pkgs.values()], shipped = all.filter((p) => p.bin && !/test|bench|fixture|oracle|🧪/i.test(p.name + p.dir));
const bad = shipped.map((p) => enabledFrom(p)).filter(Boolean) as string[][];
console.log(`packages ${all.length}, binaries and components ${shipped.length}, of which reach ${TARGET}[testkit] without dev-dependencies: ${bad.length}`);
const causes = new Map<string, number>(); for (const c of bad) causes.set(c.slice(-4).join(" > "), (causes.get(c.slice(-4).join(" > ")) ?? 0) + 1);
for (const [c, n] of [...causes].sort((a, b) => b[1] - a[1]).slice(0, 12)) console.log(n, c);
for (const c of bad.filter((c) => c[0].includes("norm")).slice(0, 3)) console.log("norm:", c.join(" > "));
const control = all.find((p) => p.name === "semio-s-plugin-norm-app-surface-live-core"); console.log("norm packages found", all.filter((p) => p.name.includes("norm")).length, !!control);
