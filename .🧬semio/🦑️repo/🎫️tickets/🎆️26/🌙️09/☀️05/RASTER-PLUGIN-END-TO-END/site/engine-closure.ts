/** 🧱️ Requires the live checkout to equal the bundle tree over everything the three engine packages compile from.
 * <bun> <this file> <tree>, from the live workspace root. */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, normalize, resolve } from "node:path";

const tree = resolve(process.argv[2]!);
const engines = [
  "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/Cargo.toml",
  "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/Cargo.toml",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml",
];
const toml = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));
const workspace = toml("Cargo.toml").workspace?.dependencies ?? {};
const seen = new Set<string>(), queue = [...engines], files = new Set<string>();
while (queue.length) {
  const manifest = queue.pop()!;
  if (seen.has(manifest) || !existsSync(manifest)) continue;
  seen.add(manifest);
  const crate = toml(manifest), tables = [crate.dependencies, crate["build-dependencies"]];
  for (const [target, table] of Object.entries<any>(crate.target ?? {})) if (!/windows|unix|target_os/u.test(target)) tables.push(table.dependencies, table["build-dependencies"]);
  for (const table of tables) for (const [name, row] of Object.entries<any>(table ?? {})) {
    if (row?.path) queue.push(normalize(join(dirname(manifest), row.path, "Cargo.toml")));
    else if (row?.workspace && workspace[name]?.path) queue.push(normalize(join(workspace[name].path, "Cargo.toml")));
  }
  const roots = new Set([dirname(manifest), ...[crate.lib, ...(crate.bin ?? [])].filter((entry) => entry?.path).map((entry) => normalize(join(dirname(manifest), dirname(entry.path))))]);
  const walk = (folder: string): void => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) { if (!["target", "node_modules", ".cache"].includes(entry.name) && !entry.name.startsWith("🧪") && !existsSync(join(path, "Cargo.toml"))) walk(path); }
      else if (/\.rs$|^Cargo\.toml$/u.test(entry.name)) files.add(path);
    }
  };
  for (const root of roots) if (existsSync(root)) walk(root);
}
const digest = (path: string) => (existsSync(path) ? createHash("sha256").update(readFileSync(path)).digest("hex") : "absent");
/** 🆕️ A file only the live checkout has enters a build only through a reference in an existing file, and those are all compared, so it is
 * listed and does not refuse; a changed file, or one the live checkout lost, does. */
const added = [...files].filter((path) => !existsSync(join(tree, path)));
const gone: string[] = [];
for (const manifest of seen) { const folder = join(tree, dirname(manifest)); if (existsSync(folder)) for (const entry of readdirSync(folder)) if (/\.rs$/u.test(entry) && !existsSync(join(dirname(manifest), entry))) gone.push(join(dirname(manifest), entry)); }
const differing = [...files].filter((path) => !added.includes(path) && digest(path) !== digest(join(tree, path))).concat(gone);
console.log(`crates ${seen.size}, files ${files.size}, changed or lost against the tree ${differing.length}, only in live ${added.length}`);
for (const path of differing.slice(0, 40)) console.log(path);
for (const path of added.slice(0, 20)) console.log(`only in live: ${path}`);
process.exit(differing.length ? 1 : 0);
