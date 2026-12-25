/** 🧭️ Runs the compiler admission's own source closure over every entry of the local packages the BIM component and the descriptor emitter depend on in one snapshot, without compiling, and counts bytes, files and lines against the limits of the snapshot's build policy, including its rows for single crates.
 * All-BIM variant: also measures every BIM package that neither root reaches (test crates). Overlay variant: `<copy-root>` holds only the BIM plugin and replaces that folder of the live tree; packages that no lock file lists yet are reached through their manifests.
 * usage: repo tools exec --light bun -- <this file> <live-root> <copy-root> */
import {existsSync, readFileSync, readdirSync} from "node:fs";
import {execFileSync} from "node:child_process";
import {readFile} from "node:fs/promises";
import {dirname, join, normalize, relative, resolve} from "node:path";
import {readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {limitsCfgSetsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root = resolve(process.argv[2]!);
const copy = resolve(process.argv[3]!), bim = "✏️s/🔌️plugins/🏙️bim";
const overlay = (path: string) => {const local = relative(root, resolve(root, path)); return local.startsWith(bim) ? join(copy, local) : join(root, local);};
const read = (path: string) => readFile(overlay(path)).catch(() => null);
const walk = (path: string): string[] => readdirSync(join(copy, path), {withFileTypes: true}).flatMap(entry => entry.isDirectory() ? walk(join(path, entry.name)) : [join(path, entry.name)]);
const toml = (path: string): any => Bun.TOML.parse(readFileSync(overlay(path), "utf8"));
const manifests = new Map<string, {path: string; document: any}[]>();
const listed = execFileSync("git", ["-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*Cargo.toml"], {maxBuffer: 1 << 28}).toString().split("\0").filter(path => path && !path.startsWith(bim) && !path.startsWith(".") && existsSync(join(root, path)));
for (const path of [...listed, ...walk(bim).filter(path => path.endsWith("Cargo.toml"))]) {
  let document: any;
  try {document = toml(path);} catch {continue;}
  if (document.package) manifests.set(document.package.name, [...manifests.get(document.package.name) ?? [], {path, document}]);
}
const emitter = toml("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml").package.name;
const units = new Map<string, any>();
for (const [lock, start] of [["🌎️hub/Cargo.lock", "semio-hub-bim-component"], ["Cargo.lock", emitter]] as const) {
  const depends = new Map<string, string[]>();
  for (const row of toml(lock).package) depends.set(row.name, [...depends.get(row.name) ?? [], ...(row.dependencies ?? []).map((name: string) => name.split(" ")[0]!)]);
  const todo = [start], seen = new Set<string>();
  while (todo.length) {
    const name = todo.pop()!;
    if (seen.has(name)) continue;
    seen.add(name);
    todo.push(...depends.get(name) ?? []);
    for (const {path, document} of manifests.get(name) ?? []) if (path.startsWith(bim)) for (const table of [document.dependencies, document["build-dependencies"]]) todo.push(...Object.entries(table ?? {}).map(([key, value]: [string, any]) => value.package ?? key));
  }
  console.log(`[closure] ${start}: ${seen.size} packages, ${[...seen].filter(name => manifests.has(name)).length} local`);
  for (const name of seen) for (const {path, document} of manifests.get(name) ?? []) units.set(path, document);
}
/** 📌️ In the hub lock only through `semio-hub-draw` and `semio-hub-space`; no BIM component build has compiled it (logs 123, 130, 134). */
const debts = new Set<string>(["semio-s-artifact-draw-drawing-model"]);
type Limits = {maxSourceBytes: number; maxSourceFiles: number; maxActiveLines: number};
type LimitRow = Limits & {manifest: string; packageName: string; kind: string};
const boundary: Limits & {unitLimits?: LimitRow[]} = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).storage.sourceBoundary;
for (const list of manifests.values()) for (const {path, document} of list) if (path.startsWith(bim)) units.set(path, document);
let failures = 0, checked = 0;
for (const [manifest, document] of units) {
  const base = dirname(manifest), entries: string[] = [];
  const library = normalize(join(base, document.lib?.path ?? "src/lib.rs"));
  if (document.lib || existsSync(overlay(library))) entries.push(library);
  const build = document.package.build ?? (existsSync(overlay(join(base, "build.rs"))) ? "build.rs" : undefined);
  if (build) entries.push(normalize(join(base, build)));
  for (const binary of document.bin ?? []) if (binary.path) entries.push(normalize(join(base, binary.path)));
  const libraryLimits = boundary.unitLimits?.find(row => row.kind === "library" && row.manifest === manifest && row.packageName === document.package.name) ?? boundary;
  for (const entry of entries) for (const set of limitsCfgSetsV1(Object.keys(document.features ?? {}))) {
    checked++;
    try {
      const inputs = await readRustSourceClosureV1([resolve(root, entry)], root, set.cfg, read, {manifestDirectory: resolve(root, base), generated: () => undefined, compilerGenerated: () => undefined});
      const all = rustSourceCountsV1(inputs), limits = entry === library ? libraryLimits : boundary, over = (count: typeof all) => count.bytes > limits.maxSourceBytes || count.files > limits.maxSourceFiles || count.lines > limits.maxActiveLines;
      const features = document.features ?? {}, chosen = new Set<string>(), add = (name: string) => {if (name in features && !chosen.has(name)) {chosen.add(name); for (const next of features[name]) add(next);}};
      add("default");
      const count = over(all) ? rustSourceCountsV1(await readRustSourceClosureV1([resolve(root, entry)], root, [...set.cfg.filter((row: string) => !row.startsWith("feature=")), ...[...chosen].map(name => `feature="${name}"`)], read, {manifestDirectory: resolve(root, base), generated: () => undefined, compilerGenerated: () => undefined})) : all;
      if (over(all) && !over(count)) console.log(`[closure] over only with every feature ${document.package.name} ${set.name}: ${count.bytes} bytes, ${count.files} files, ${count.lines} lines by default`);
      if (over(count)) {
        const debt = debts.has(document.package.name);
        if (!debt) failures++;
        console.log(`[closure] ${debt ? "not compiled for BIM:" : "OVER THE LIMIT"} ${document.package.name} ${set.name}: ${count.bytes} bytes, ${count.files} files, ${count.lines} lines`);
      } else if (count.bytes > limits.maxSourceBytes * 0.95 || count.lines > limits.maxActiveLines * 0.95) console.log(`[closure] close ${document.package.name} ${set.name}: ${count.bytes} bytes, ${count.files} files, ${count.lines} lines`);
    } catch (error) {
      failures++;
      console.log(`[closure] ${set.name} ${entry}: ${String((error as Error).message).slice(0, 400)}`);
    }
  }
}
console.log(`[closure] ${units.size} packages, ${checked} closures, ${failures} failure(s)`);
