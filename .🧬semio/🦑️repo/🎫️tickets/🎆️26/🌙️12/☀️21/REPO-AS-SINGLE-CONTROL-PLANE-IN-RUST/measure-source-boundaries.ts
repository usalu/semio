/** 📏️ Measures every workspace compile unit in the dependency closure of the `repo` binaries against the source boundary, through the preflight's own closure reader. */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
const root = process.cwd();
const load = (path: string) => import(join(root, path));
const { readRustSourceClosureV1, rustSourceCountsV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const policy = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8"));
const find = (value: any): any => value && typeof value === "object" ? value.sourceBoundary ?? Object.values(value).map(find).find(Boolean) : undefined;
const boundary = find(policy);
const metadata = JSON.parse(readFileSync(process.argv[2]!, "utf8"));
const rootName = process.argv[3] ?? "semio-framework-repo-cli";
const members = new Set<string>(metadata.workspace_members);
const packages = new Map<string, any>(metadata.packages.map((row: any) => [row.id, row]));
const nodes = new Map<string, any>(metadata.resolve.nodes.map((row: any) => [row.id, row]));
const closure = new Set<string>();
const queue = [metadata.packages.find((row: any) => row.name === rootName && members.has(row.id)).id];
while (queue.length) {
  const id = queue.pop()!;
  if (closure.has(id)) continue;
  closure.add(id);
  for (const edge of nodes.get(id)?.deps ?? []) if (edge.dep_kinds.some((kind: any) => kind.kind !== "dev")) queue.push(edge.pkg);
}
const printed = Bun.spawnSync(["rustc", "--print", "cfg"]).stdout.toString().trim().split("\n").map(line => line.replace(/="(.*)"$/u, "=$1"));
const rows: any[] = [];
for (const id of closure) {
  const pack = packages.get(id);
  if (!members.has(id) && !pack.manifest_path.startsWith(root + "/")) continue;
  const manifest = relative(root, pack.manifest_path);
  const features = (nodes.get(id)?.features ?? []).map((feature: string) => "feature=" + feature);
  for (const target of pack.targets) {
    const kind = target.kind.includes("bin") ? "bin" : target.kind.some((name: string) => ["lib", "rlib", "proc-macro", "cdylib", "staticlib"].includes(name)) ? "library" : undefined;
    if (!kind) continue;
    for (const mode of ["release", "test"]) {
      const cfg = [...printed.filter(line => mode === "test" || line !== "debug_assertions"), ...features, ...mode === "test" ? ["test"] : []];
      const own = pack.metadata?.semio?.["rust-source-boundary"];
      const declared = boundary.unitLimits.find((row: any) => row.manifest === manifest && row.target === target.name.replaceAll("-", "_") && row.kind === (mode === "test" ? "test" : kind)) ?? boundary;
      const limits = { files: Math.min(declared.maxSourceFiles, own?.maxSourceFiles ?? Infinity), bytes: Math.min(declared.maxSourceBytes, own?.maxSourceBytes ?? Infinity), lines: Math.min(declared.maxActiveLines, own?.maxActiveLines ?? Infinity) };
      try {
        const inputs = await readRustSourceClosureV1([target.src_path], root, cfg, async (path: string) => existsSync(path) ? readFileSync(path) : null, { manifestDirectory: dirname(pack.manifest_path), generated: () => undefined, compilerGenerated: () => undefined });
        const counts = rustSourceCountsV1(inputs);
        const ratio = Math.max(counts.files / limits.files, counts.bytes / limits.bytes, counts.lines / limits.lines);
        rows.push({ crate: pack.name, kind, mode, files: counts.files, bytes: counts.bytes, lines: counts.lines, limits, ratio: Math.round(ratio * 1000) / 1000 });
      } catch (error) {
        rows.push({ crate: pack.name, kind, mode, error: String(error).slice(0, 300), ratio: -1 });
      }
    }
  }
}
rows.sort((a, b) => b.ratio - a.ratio);
console.log(`closure packages=${closure.size} measured=${rows.length}`);
for (const row of rows) if (row.ratio < 0 || row.ratio > Number(process.argv[4] ?? 0.9)) console.log(JSON.stringify(row));
