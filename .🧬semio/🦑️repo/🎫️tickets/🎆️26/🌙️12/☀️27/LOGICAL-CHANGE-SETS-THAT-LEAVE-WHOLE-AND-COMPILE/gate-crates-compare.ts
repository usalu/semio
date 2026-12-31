/** 🔬️ The gate's own reading of Cargo beside the whole Rust graph and beside crate-folder.py's source: owner, direct dependents and time for crates sampled from a saved table of rustGraphV1, the files and peak memory of a carried source, and the lock gaps of the workspaces named.
 * The two staged modules are read from `🗑️generated/m` (copies of the stage with their imports pointing at live).
 * usage: repo tools exec bun -- gate-crates-compare.ts <rows.json> <crates|source|locks> [<crate or workspace manifest>...] */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, posix, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../.."), [table, kind, ...named] = process.argv.slice(2);
const crates = await import("./🗑️generated/m/crates.ts"), source = await import("./🗑️generated/m/source.ts");
const rows: any[] = JSON.parse(readFileSync(table!, "utf8")), out: unknown[] = [];
const say = (row: unknown): void => { out.push(row); console.log(JSON.stringify(row)); };
if (kind === "crates") {
  const fit = rows.filter((row) => row.lib).sort((a, b) => (a.n < b.n ? -1 : 1));
  const picked = [...fit.filter((row) => row.dependents.length >= 3).filter((_, at) => at % 37 === 0).slice(0, 10), ...fit.filter((_, at) => at % 179 === 0)].slice(0, 30);
  let started = performance.now();
  const tree = crates.gateDiskTreeV1(root);
  await tree.prepare!();
  say({ manifests: tree.manifests().length, readMs: Math.round(performance.now() - started) });
  for (const row of picked) {
    started = performance.now();
    const graph = crates.gateNeighbourhoodV1([row.lib], tree), found = [...graph.owners].filter(([directory]) => row.lib.startsWith(directory + "/")).sort((a, b) => b[0].length - a[0].length)[0]?.[1];
    const dependents = [...(found ? graph.reverse.get(found) ?? [] : [])].sort(), wanted = [...row.dependents].sort();
    say({ crate: row.n, ms: Math.round(performance.now() - started), owner: found === row.n, same: JSON.stringify(dependents) === JSON.stringify(wanted), dependents: wanted.length, ...JSON.stringify(dependents) === JSON.stringify(wanted) ? {} : { extra: dependents.filter((name: string) => !wanted.includes(name)).slice(0, 4), lacking: wanted.filter((name: string) => !dependents.includes(name)).slice(0, 4) } });
  }
}
if (kind === "source") for (const name of named) {
  const row = rows.find((other) => other.n === name)!, started = performance.now();
  const found = source.gateSourceV1(root, crates.gateDiskTreeV1(root), row.ws, [row.dir], []), selectMs = Math.round(performance.now() - started);
  const folder = join(import.meta.dir, "🗑️generated", "laid");
  const laying = performance.now();
  await source.gateLaySourceV1(root, folder, found.files, new Map(), new AbortController().signal);
  writeFileSync(join(import.meta.dir, "🗑️generated", `source-${name}.json`), JSON.stringify(found.files));
  say({ crate: name, files: found.files.length, selectMs, layMs: Math.round(performance.now() - laying), missing: found.missing.slice(0, 8), maxResidentKiB: process.resourceUsage().maxRSS });
}
if (kind === "locks") for (const manifest of named) {
  const started = performance.now(), gaps = crates.gateLockGapsV1(manifest, crates.gateDiskTreeV1(root));
  say({ workspace: posix.dirname(manifest), ms: Math.round(performance.now() - started), gaps: gaps.length, first: gaps.slice(0, 3).map(crates.gateLockLineV1) });
}
writeFileSync(join(import.meta.dir, "🗑️generated", `gate-crates-compare-${kind}.json`), JSON.stringify(out, null, 1));
