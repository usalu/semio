/** 🧱️ Source bytes, files and active lines of every crate of the energy component against its boundary, live and with the unmounted files added, without compiling.
 * usage: bun <this file> <shard>/<shards> <folder>   measures one shard into the folder
 *        bun <this file> report <folder>            joins the shards and adds the unmounted files */
import {appendFileSync, existsSync, readdirSync, readFileSync, statSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename, dirname, join, relative, resolve} from "node:path";
import {limitsCfgSetsV1, limitsMeasureCrateV1, limitsReadCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import caching from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../.."), energy = join(root, "✏️s/🔌️plugins/🔋️energy");
const SKIPPED = new Set(["node_modules", ".cache", ".git", "target", ".🧬semio", "🗑️generated"]);
function walk(folder: string, keep: (name: string) => boolean, found: string[] = []): string[] {
  for (const entry of readdirSync(folder, {withFileTypes: true})) {
    if (SKIPPED.has(entry.name)) continue;
    const path = join(folder, entry.name);
    if (entry.isDirectory()) walk(path, keep, found);
    else if (keep(entry.name)) found.push(path);
  }
  return found;
}

type Count = {bytes: number; files: number; lines: number};
type Measured = {crate: {name: string; manifest: string}; limit: Count; build: Count; test: Count; members: string[]; own: boolean};
const folder = process.argv[3]!;

/** 📏️ Measures every shards-th crate of the energy component and writes the rows. */
async function measure(): Promise<void> {
  const manifests = new Map<string, string>();
  const started = performance.now(), note = (text: string) => console.error(`[limits] ${((performance.now() - started) / 1000).toFixed(0)} s ${text}`);
  for (const path of ["✏️s", "🧰️framework", "🌎️hub"].flatMap(folder => walk(join(root, folder), name => name === "Cargo.toml"))) {
    const name = /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/msu.exec(readFileSync(path, "utf8"))?.[1];
    if (name && !manifests.has(name)) manifests.set(name, relative(root, path));
  }
  const depends = new Map<string, string[]>();
  for (const row of (Bun.TOML.parse(readFileSync(join(root, "🌎️hub/Cargo.lock"), "utf8")) as any).package) depends.set(row.name, [...depends.get(row.name) ?? [], ...(row.dependencies ?? []).map((name: string) => name.split(" ")[0]!)]);
  const names = new Set<string>(), todo = ["semio-hub-energy-component"];
  while (todo.length) {
    const name = todo.pop()!;
    if (names.has(name)) continue;
    names.add(name);
    todo.push(...depends.get(name) ?? []);
  }
  const paths = new Set([...names].flatMap(name => manifests.get(name) ?? []));
  for (const path of walk(energy, name => name === "Cargo.toml")) paths.add(relative(root, path));
  const [shard, shards] = process.argv[2]!.split("/").map(Number) as [number, number];
  note(`${paths.size} manifests`);

  const done = join(folder, `shard-${shard}.jsonl`);
  const seen = new Set(existsSync(done) ? readFileSync(done, "utf8").split("\n").filter(Boolean).map(line => JSON.parse(line).crate.manifest) : []);
  for (const [index, manifest] of [...paths].sort().entries()) {
    if (index % shards !== shard || seen.has(manifest) || manifest.includes("🧬️mutations/🧭️selection/")) continue;
    console.error(`[limits] at ${manifest}`);
    if (index % 25 < shards) note(`crate ${index}`);
    const crate = limitsReadCrateV1(root, manifest);
    if (!crate) continue;
    const count = async (kinds: ("lib" | "bin" | "build" | "lib-test")[]) => limitsMeasureCrateV1(root, crate, {kinds});
    const build = await count(["lib", "bin", "build"]), test = await count(["lib-test"]);
    if (!build) continue;
    const of = (closure: typeof build | undefined): Count => ({bytes: closure?.physical.bytes.value ?? 0, files: closure?.physical.files.value ?? 0, lines: closure?.lines ?? 0});
    const unit = (kind: "lib" | "lib-test") => {
      const entry = crate.entries.find(one => one.kind === kind);
      return (entry ? effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary as any, crate.ownBoundary, {manifest: crate.manifest, packageName: crate.name, target: entry.target, kind: entry.unitKind}) : crate.boundary) as any;
    };
    const boundary = unit("lib");
    appendFileSync(done, JSON.stringify({crate: {name: crate.name, manifest: crate.manifest}, limit: {bytes: boundary.maxSourceBytes, files: boundary.maxSourceFiles, lines: boundary.maxActiveLines}, build: of(build), test: of(test), members: [...new Set([...build.members, ...test?.members ?? []])], own: manifest.startsWith("✏️s/🔌️plugins/🔋️energy")}) + "\n");
  }
}
if (process.argv[2] !== "report") {
  await measure();
  process.exit(0);
}
const measured: Measured[] = readdirSync(folder).filter(name => /^shard-\d+\.jsonl$/u.test(name)).flatMap(name => readFileSync(join(folder, name), "utf8").split("\n").filter(Boolean).map(line => JSON.parse(line)));

const mounted = new Set(measured.flatMap(row => [...row.members].map(path => resolve(root, path))));
const midnight = new Date("2026-12-23T00:00:00").getTime();
const chart = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart");
const fresh = [...walk(energy, name => name.endsWith(".rs")), ...walk(chart, name => name.endsWith(".rs"))].filter(path => !mounted.has(path) && statSync(path).birthtimeMs >= midnight);
const set = limitsCfgSetsV1([]).find(one => one.name === "wasm32")!;
function owner(path: string): Measured | undefined {
  for (let folder = dirname(path); folder.startsWith(root) && folder !== root; folder = dirname(folder)) {
    const module = join(folder, "🦀️.rs");
    if (module === path || !mounted.has(module)) continue;
    return measured.find(row => [...row.members].some(member => resolve(root, member) === module));
  }
  return undefined;
}
const added = new Map<Measured, {path: string; bytes: number; lines: number; test: boolean}[]>(), orphans: string[] = [];
for (const path of fresh) {
  const row = owner(path), test = path.includes("/🧪️tests/");
  if (!row) {orphans.push(relative(root, path)); continue;}
  let lines = 0, bytes = statSync(path).size;
  try {
    const inputs = await readRustSourceClosureV1([path], root, set.cfg, one => readFile(one).catch(() => null), {manifestDirectory: resolve(root, dirname(row.crate.manifest)), generated: () => undefined, compilerGenerated: () => undefined});
    const own = inputs.find(input => resolve(root, input.path) === path) as {activeLines: number; bytes: number} | undefined;
    lines = own?.activeLines ?? 0;
    bytes = own?.bytes ?? bytes;
  } catch {}
  if (!lines) lines = readFileSync(path, "utf8").split("\n").filter(line => line.trim() && !line.trim().startsWith("//")).length;
  added.set(row, [...added.get(row) ?? [], {path: relative(root, path), bytes, lines, test}]);
}

const share = (count: Count, limit: Count) => Math.max(count.bytes / limit.bytes, count.files / limit.files, count.lines / limit.lines);
const after = (row: Measured, test: boolean): Count => {
  const files = (added.get(row) ?? []).filter(file => test || !file.test), base = test ? row.test : row.build;
  return {bytes: base.bytes + files.reduce((sum, file) => sum + file.bytes, 0), files: base.files + files.length, lines: base.lines + files.reduce((sum, file) => sum + file.lines, 0)};
};
const text = (count: Count, limit: Count) => `${Math.round(share(count, limit) * 100)} % (${count.bytes} B, ${count.files} f, ${count.lines} l)`;
const rows = measured.map(row => ({row, worst: Math.max(share(row.build, row.limit), share(row.test, row.limit), share(after(row, false), row.limit), share(after(row, true), row.limit))})).filter(entry => entry.worst > 0.8).sort((a, b) => b.worst - a.worst);
console.log(`measured ${measured.length} crates (${measured.filter(row => row.own).length} energy), ${fresh.length} unmounted files`);
for (const {row} of rows) {
  console.log(`\n## ${row.crate.name} | ${row.crate.manifest} | limit ${row.limit.bytes} B ${row.limit.files} f ${row.limit.lines} l`);
  console.log(`build now ${text(row.build, row.limit)} | after ${text(after(row, false), row.limit)}`);
  console.log(`test  now ${text(row.test, row.limit)} | after ${text(after(row, true), row.limit)}`);
  for (const file of (added.get(row) ?? []).sort((a, b) => b.lines - a.lines).slice(0, 25)) console.log(`  + ${file.lines} l ${file.path.replace(/^.*?🪆️subsets\/✳️any\//u, "A/").replace("✏️s/🔌️plugins/🔋️energy/", "E/")}`);
}
console.log(`\nunassigned unmounted files: ${orphans.length}`);
for (const path of orphans.slice(0, 40)) console.log("  ? " + path);
