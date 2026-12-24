/** 🔎️ Counts, without a compiler, which stored entries of a unit cache the real lookup would serve. Runs on a scratch copy of the entry
 * index with copies of the store module whose host-hold, lane-pin and claim writes are removed; the cache itself is only read.
 * usage: repo tools exec --light bun -- <this file> <unit-cache-root> <scratch-dir> <store-module-without> <store-module-with> [<workspace root>…]
 * A unit is "served" when the lookup holds and, for every dependency unit that is stored, a served variant of that unit has one of the
 * bytes this unit was compiled against. */
import {createHash} from "node:crypto";
import {copyFileSync, cpSync, mkdirSync, readFileSync, readdirSync, rmSync} from "node:fs";
import {dirname, join, resolve} from "node:path";

const [cache, scratch, without, withFix, ...workspaces] = process.argv.slice(2) as string[];
rmSync(scratch!, {recursive: true, force: true});
cpSync(join(cache!, "e"), join(scratch!, "e"), {recursive: true, preserveTimestamps: true});
const units = new Map<string, any[]>();
for (const shard of readdirSync(join(scratch!, "e"))) for (const key of readdirSync(join(scratch!, "e", shard))) {
  const directory = join(scratch!, "e", shard, key), entries: any[] = [];
  for (const name of readdirSync(directory).filter(name => name.endsWith(".json")).sort().reverse()) try {entries.push(JSON.parse(readFileSync(join(directory, name), "utf8")));} catch {}
  if (entries.length) units.set(key, entries);
}
const list = (path: string): string[] => {try {return readdirSync(path);} catch {return [];}};
const digests = new Map<string, string | null>();
const digest = (file: string): string | null => {
  if (!digests.has(file)) {try {digests.set(file, createHash("sha256").update(readFileSync(file)).digest("hex"));} catch {digests.set(file, null);}}
  return digests.get(file)!;
};
const registry = join(process.env.CARGO_HOME_OF_CACHE ?? join(cache!, "../cargo/home"), "registry/src"), crates = list(registry).flatMap(index => list(join(registry, index)).map(name => join(registry, index, name)));
const manifests = new Set<string>();
for (const workspace of workspaces) for (const path of new Bun.Glob("**/Cargo.toml").scanSync({cwd: workspace, dot: false, followSymlinks: false, onlyFiles: true}))
  if (!path.includes("node_modules")) manifests.add(dirname(join(workspace, path)));
const outDirectories = list(join(cache!, "l")).flatMap(lane => [...new Bun.Glob("**/build/*/*/out").scanSync({cwd: join(cache!, "l", lane), onlyFiles: false, dot: true})].map(path => join(cache!, "l", lane, path)));
const lane = join(scratch!, "lane"), tokens = {cwd: "@@semio-cwd@@", workspace: "@@semio-ws@@", cargoHome: "@@semio-cargo-home@@", rustupHome: "@@semio-rustup-home@@", sysroot: "@@semio-sysroot@@"};
const cargoHome = process.env.CARGO_HOME_OF_CACHE ?? resolve(cache!, "../cargo/home");
const contexts = new Map<string, {cwd: string; roots: any[]; environment: Record<string, string>}>();
for (const [key, entries] of units) {
  const entry = entries[0], rows: {path: string; sha256: string | null}[] = entry.dependencies;
  const generated = rows.find(row => row.path.startsWith("@@semio-gen@@"));
  const recorded = entry.environment.find((row: any) => row.name === "OUT_DIR")?.value as string | undefined;
  const out = generated === undefined ? undefined : recorded?.replace("@@semio-lane@@", lane) ?? join(lane, key, "out");
  if (out !== undefined) for (const row of rows.filter(row => row.path.startsWith("@@semio-gen@@"))) {
    const source = outDirectories.find(directory => digest(row.path.replace("@@semio-gen@@", directory)) === row.sha256);
    if (source === undefined) continue;
    const target = row.path.replace("@@semio-gen@@", out);
    mkdirSync(dirname(target), {recursive: true});
    copyFileSync(row.path.replace("@@semio-gen@@", source), target);
    digests.delete(target);
  }
  const perPackage = rows.some(row => row.path.includes(tokens.cwd)), name = entry.crate.replaceAll("_", "-");
  const own = crates.filter(path => path.slice(path.lastIndexOf("/") + 1).replaceAll("_", "-").startsWith(name + "-"));
  let best: {cwd: string; workspace: string; score: number} | undefined;
  for (const workspace of workspaces) {
    for (const cwd of perPackage ? own.length > 0 ? own : [workspace, ...manifests, ...crates] : [workspace]) {
      let score = 0;
      for (const row of rows) {
        const path = row.path.replace(tokens.workspace, workspace).replace(tokens.cwd, cwd).replace(tokens.cargoHome, cargoHome).replace("@@semio-gen@@", out ?? "@@missing@@");
        if (digest(resolve(cwd, path)) !== row.sha256) break;
        score++;
      }
      if (!best || score > best.score) best = {cwd, workspace, score};
      if (score === rows.length) break;
    }
    if (best!.score === rows.length) break;
  }
  const {cwd, workspace} = best!;
  const roots = [{path: workspace, token: tokens.workspace}, {path: cwd, token: tokens.cwd}, {path: cargoHome, token: tokens.cargoHome}].sort((a, b) => b.path.length - a.path.length);
  const environment: Record<string, string> = {SEMIO_COMPILER_RESOURCE_ROOT: join(lane, "semio-compiler-resources")};
  for (const row of entry.environment) if (row.name !== "SEMIO_COMPILER_RESOURCE_ROOT" && row.value !== null)
    environment[row.name] = row.value.replaceAll("@@semio-lane@@", lane).replaceAll(tokens.workspace, workspace).replaceAll(tokens.cwd, cwd).replaceAll(tokens.cargoHome, cargoHome);
  if (out !== undefined) environment.OUT_DIR = out;
  contexts.set(key, {cwd, roots, environment});
}
const built = (entry: any): string[] => entry.outputs.filter((row: any) => !row.template && row.bytes > 0 && /\.(rlib|rmeta|so|dylib|wasm|a)$/u.test(row.name)).map((row: any) => row.sha256);
const resourceRows = (row: any): boolean => row.name === "SEMIO_COMPILER_RESOURCE_ROOT";
console.log("keys", units.size, "entries", [...units.values()].reduce((sum, entries) => sum + entries.length, 0),
  "| keys whose newest entry records the variable", [...units.values()].filter(entries => entries[0].environment.some(resourceRows)).length,
  "of them without a value", [...units.values()].filter(entries => entries[0].environment.some((row: any) => resourceRows(row) && row.value === null)).length,
  "| keys with several output sets", [...units.values()].filter(entries => new Set(entries.map(entry => built(entry).sort().join())).size > 1).length);
for (const [label, module] of [["without fix", without], ["with fix", withFix]] as const) {
  const {lookupUnitV1} = await import(resolve(module!));
  const found = new Map<string, any>(), reasons = new Map<string, string>();
  for (const [key, context] of contexts) {
    const seen = new Set<string>();
    const entry = lookupUnitV1(scratch!, key, {...context, laneRoot: lane, stampDirectory: undefined, onMiss: (reason: string) => seen.add(reason)});
    if (entry) found.set(key, entry); else reasons.set(key, [...seen].sort().join("+") || "absent");
  }
  const blocked = new Set<string>();
  for (let changed = true; changed;) {
    changed = false;
    for (const [key, entry] of found) {
      if (blocked.has(key)) continue;
      const externs = new Set<string>(entry.retention?.externs ?? []);
      const stale = (entry.retention?.units ?? []).some((producer: string) => {
        const variants = units.get(producer);
        if (!variants) return false;
        const served = !blocked.has(producer) && found.has(producer) ? built(found.get(producer)) : [];
        return !served.some(sha => externs.has(sha)) && (served.length > 0 || variants.some(variant => built(variant).some(sha => externs.has(sha))) || !found.has(producer) || blocked.has(producer));
      });
      if (stale) {blocked.add(key); changed = true;}
    }
  }
  if (process.env.DEBUG_LOOKUP && label === "with fix") for (const [key, reason] of reasons) console.log("  [root]", reason, units.get(key)![0].crate, units.get(key)![0].dependencies.filter((row: any) => !row.path.includes("@@")).find((row: any) => digest(resolve(contexts.get(key)!.cwd, row.path)) !== row.sha256)?.path ?? "");
  const tally = new Map<string, number>(), add = (name: string) => tally.set(name, (tally.get(name) ?? 0) + 1);
  for (const key of units.keys()) add(found.has(key) ? blocked.has(key) ? "miss: a dependency's recorded bytes are not the ones served" : "served" : "miss: " + reasons.get(key));
  const own = [...units.keys()].filter(key => found.has(key)).length;
  console.log(`\n== ${label}: lookup holds for ${own} of ${units.size} keys`);
  for (const [name, count] of [...tally].sort((a, b) => b[1] - a[1])) console.log(String(count).padStart(6), name);
}
rmSync(scratch!, {recursive: true, force: true});
