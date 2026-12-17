import { readdirSync, statSync } from "node:fs";
import { join, posix } from "node:path";

const checkout = process.cwd();
const overlay = process.argv[2]!;
const base = join(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const { readRustPolicyV1, rustGraphV1, rustMountedRootsByCrateV1 } = await import(join(base, "🦀️rust-change/🟦️.ts"));
const { cargoFingerprintRootsV1, createRustCargoSourceReaderV1 } = await import(join(base, "🦀️rust-change/📖️cargo-source/🟦️.ts"));
const { cargoFingerprintV1, cargoReachV1 } = await import(join(base, "🧭️invocation/🗓️schedule/🟦️.ts"));

const graph = rustGraphV1(overlay);
const original = createRustCargoSourceReaderV1(overlay, graph);
const walks = new Map<string, number>();
const reader: typeof original = {
  async *files(directory) {
    let files = 0;
    try { for await (const file of original.files(directory)) { files++; yield file; } }
    catch (error) { console.error("source directory", directory, error); throw error; }
    finally { walks.set(directory, files + (walks.get(directory) ?? 0)); }
  },
  async digest(path) {
    try { return await original.digest(path); }
    catch (error) { console.error("source file", path, error); throw error; }
  },
};
const name = process.argv[3] ?? "semio-os-mcp";
console.log("selected", name, graph.directories.get(name), "graph packages", graph.directories.size);
const broadRoot = "🧰️framework/🛍️products/💻️os/🔨️modules";
const broadOwner = graph.owners.get(broadRoot);
console.log("broad mounted directory", broadOwner, broadOwner === undefined ? undefined : graph.directories.get(broadOwner));
if (process.argv[4] === "owners") process.exit(0);
const reach = cargoReachV1({ packages: [name], excluded: [], workspace: false }, graph, () => undefined)!;
const mounts = rustMountedRootsByCrateV1(graph, reach);
console.log("package closure", reach.size, "mounted paths", [...mounts.values()].flat().length);
if (process.argv[4] === "estimate") {
  const excluded = new Set(readRustPolicyV1().excludedSegments);
  const census = new Map<string, {entries: number; bytes: number}>();
  const uniqueFiles = new Map<string, number>();
  const count = (directory: string): {entries: number; bytes: number} => {
    if (census.has(directory)) return census.get(directory)!;
    let rows;
    try { rows = readdirSync(join(overlay, directory), { withFileTypes: true }); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return {entries: 0, bytes: 0};
      throw error;
    }
    let entries = rows.length, bytes = 0;
    for (const row of rows) {
      const path = posix.join(directory, row.name);
      if (excluded.has(row.name)) continue;
      if (row.isDirectory() && !graph.byDirectory.has(path)) {
        const nested = count(path);
        entries += nested.entries;
        bytes += nested.bytes;
      } else if (row.isFile()) {
        const length = uniqueFiles.get(path) ?? statSync(join(overlay, path)).size;
        uniqueFiles.set(path, length);
        bytes += length;
      }
    }
    const sizes = {entries, bytes};
    census.set(directory, sizes);
    return sizes;
  };
  let total = 0, bytes = 0;
  const scopes = [];
  for (const crate of reach) {
    const own = graph.directories.get(crate)!;
    for (const directory of cargoFingerprintRootsV1(own, mounts.get(crate) ?? [], graph)) {
      const sizes = count(directory);
      scopes.push({ crate, directory, ...sizes });
      total += sizes.entries + 1;
      bytes += sizes.bytes;
    }
  }
  console.log("estimated visits", total, "estimated bytes", bytes, "unique directories", census.size, "unique file bytes", [...uniqueFiles.values()].reduce((sum, size) => sum + size, 0));
  for (const scope of scopes.sort((a, b) => b.entries - a.entries).slice(0, 20)) console.log(JSON.stringify(scope));
  process.exit(0);
}
console.log(await cargoFingerprintV1(overlay, overlay, ["cargo", "--", "test", "-p", name], process.env, { graph, reader }));
console.log("completed paths", walks.size, "files", [...walks.values()].reduce((sum, count) => sum + count, 0));
for (const [path, count] of [...walks].sort((a, b) => b[1] - a[1]).slice(0, 20)) console.log(count, path);
