/** 📏️ Measures every workspace crate the named manifest reaches with the repository's own source admission counts and lists the ones over their limit: bun source-limits.ts <Cargo.toml> */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(import.meta.dirname, "../../../../../../.."), toml = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));
const policy = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).storage.sourceBoundary;
const cfg = ["debug_assertions", "panic=abort", 'target_arch=wasm32', "target_endian=little", "target_env=p2", "target_family=wasm", "target_feature=bulk-memory", "target_has_atomic", "target_os=wasi", "target_pointer_width=32", "target_vendor=unknown", "unix=false"].slice(1, 11);
const seen = new Set<string>(), queue = [resolve(root, Bun.argv[2]!)], analysis = createRustSourceAnalysisV1(), tables = new Map<string, any>(), over: string[] = [], failed: string[] = [];
while (queue.length) {
  const manifest = queue.pop()!; if (seen.has(manifest)) continue; seen.add(manifest);
  const m = toml(manifest), own = m.package?.workspace ? resolve(dirname(manifest), m.package.workspace, "Cargo.toml") : undefined; let up = dirname(manifest);
  while (!own && !(existsSync(join(up, "Cargo.toml")) && toml(join(up, "Cargo.toml")).workspace) && up !== root) up = dirname(up);
  const wsPath = own ?? join(up, "Cargo.toml"); if (!tables.has(wsPath)) tables.set(wsPath, toml(wsPath).workspace?.dependencies ?? {});
  const add = (deps: any) => { for (const [name, row] of Object.entries<any>(deps ?? {})) { const inherited = row?.workspace ? tables.get(wsPath)[name] : row, base = row?.workspace ? dirname(wsPath) : dirname(manifest); if (inherited?.path && !row.optional) queue.push(resolve(base, inherited.path, "Cargo.toml")); } };
  add(m.dependencies); for (const t of Object.values<any>(m.target ?? {})) add(t.dependencies);
  const entry = resolve(dirname(manifest), m.lib?.path ?? "src/lib.rs"); if (!existsSync(entry)) continue;
  const name = m.package.name, row = policy.unitLimits.find((u: any) => u.packageName === name && u.kind === "library"), own2 = m.package.metadata?.semio?.["rust-source-boundary"], cap = (key: string) => Math.min((row ?? policy)[key], own2?.[key] ?? Infinity);
  try {
    const inputs = await readRustSourceClosureV1([relative(root, entry)], root, cfg, async (path: string) => existsSync(path) ? new Uint8Array(readFileSync(path)) : null, { manifestDirectory: dirname(manifest), generated: () => undefined, compilerGenerated: undefined } as any, analysis), c = rustSourceCountsV1(inputs);
    if (c.files > cap("maxSourceFiles") || c.bytes > cap("maxSourceBytes") || c.lines > cap("maxActiveLines")) over.push(`${name}\tbytes ${c.bytes}/${cap("maxSourceBytes")}\tfiles ${c.files}/${cap("maxSourceFiles")}\tlines ${c.lines}/${cap("maxActiveLines")}\t${relative(root, manifest)}`);
  } catch (error) { failed.push(`${name}: ${String(error).slice(0, 160)}`); }
}
console.log(over.join("\n")); console.log(`${seen.size} crates, ${over.length} over, ${failed.length} not measured`); console.log([...new Set(failed.map((f) => f.replace(/^[^:]+/, "")))].slice(0, 5).join("\n")); 
