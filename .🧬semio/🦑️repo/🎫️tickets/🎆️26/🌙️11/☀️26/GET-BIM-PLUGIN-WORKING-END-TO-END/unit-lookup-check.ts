/** 🔎️ Asks the unit cache, without cargo, what a restarted build would get for every unit one earlier run looked up: the real lookup, on a
 * scratch copy of the entry index (the lane's entries stay untouched; objects are the host store's). Sources are read from the snapshot and
 * the image's Cargo registry.
 * (`repo tools exec` drops BUN_OPTIONS, so the check loads the preload itself)
 * usage: SEMIO_TOOLING_ROOT=<root> PRELOAD=tooling-from-snapshot.ts repo tools exec --light bun -- <this file> <unit-cache-root>
 *        <scratch-dir> <from-ms> <to-ms> [<key prefix>:<entry file prefix to set aside>,…] */
import {createHash} from "node:crypto";
import {cpSync, existsSync, readdirSync, readFileSync, rmSync, statSync} from "node:fs";
import {join, resolve} from "node:path";

if (process.env.PRELOAD) await import(resolve(import.meta.dir, process.env.PRELOAD));
const live = resolve(import.meta.dir, "../../../../../../.."), snapshot = process.env.SEMIO_TOOLING_ROOT!;
const library = join(live, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const {lookupUnitV1} = await import(join(library, "💾️store/🟦️.ts"));
const [cache, scratch, from, to, aside = ""] = process.argv.slice(2) as string[];
const rows = ["y/lookups.1.jsonl", "y/lookups.jsonl"].flatMap(file => existsSync(join(cache!, file)) ? readFileSync(join(cache!, file), "utf8").split("\n") : [])
  .flatMap(line => {try {return [JSON.parse(line)];} catch {return [];}});
const units = new Map<string, string>(rows.filter(row => row.lane === "g" && row.atMs >= Number(from) && row.atMs < Number(to)).map(row => [row.key, row.crate]));
const outputs = (entry: any): string => entry.outputs.filter((row: any) => /\.(rlib|rmeta|wasm|so|dylib)$/u.test(row.name)).map((row: any) => row.sha256.slice(0, 6)).join("+");
rmSync(scratch!, {recursive: true, force: true});
// A unit's working directory is not recorded: it is the one of these under which all the files its newest entry read exist.
const registry = join(cache!, "../cargo/home/registry/src"), bases = [snapshot, join(snapshot, "🌎️hub"), join(snapshot, "🧰️framework"),
  ...existsSync(registry) ? readdirSync(registry).flatMap(index => readdirSync(join(registry, index)).map(name => join(registry, index, name))) : [],
  // Member crates of the snapshot compile in their package folder.
  ...readFileSync(join(snapshot, ".snapshot.rows"), "utf8").split("\n").map(row => row.split("\t")[1] ?? "").filter(path => path.endsWith("/Cargo.toml")).map(path => join(snapshot, path, ".."))];
const digests = new Map<string, string>(), digest = (file: string): string => digests.get(file) ?? digests.set(file, createHash("sha256").update(readFileSync(file)).digest("hex")).get(file)!;
const located = (path: string, cwd: string): string => resolve(cwd, path.replace("@@semio-ws@@", snapshot).replace("@@semio-cwd@@", cwd));
const tally = new Map<string, string[]>(), add = (verdict: string, crate: string) => {tally.set(verdict, [...tally.get(verdict) ?? [], crate]);};
for (const [key, crate] of units) {
  const source = join(cache!, "e", key.slice(0, 2), key), target = join(scratch!, "e", key.slice(0, 2), key);
  if (!existsSync(source)) {add(crate.startsWith("build-script-run:") ? "no unit entry (build script run, cached elsewhere)" : "no entry", crate); continue;}
  cpSync(source, target, {recursive: true, preserveTimestamps: true});
  for (const [prefix, file] of aside.split(",").filter(Boolean).map(row => row.split(":"))) if (key.startsWith(prefix!)) for (const name of readdirSync(target)) if (name.startsWith(file!)) rmSync(join(target, name));
  const entries = readdirSync(target).sort().reverse().map(name => ({name, entry: JSON.parse(readFileSync(join(source, name), "utf8")), at: statSync(join(source, name)).mtimeMs}));
  const read = entries[0]!.entry.dependencies.filter((row: any) => !row.path.includes("@@semio-gen@@"));
  const cwd = bases.find(base => read.every((row: any) => {const file = located(row.path, base); return existsSync(file) && digest(file) === row.sha256;}))
    ?? bases.find(base => read.every((row: any) => existsSync(located(row.path, base))));
  if (cwd === undefined) {add("skipped: working directory not found", crate); if (process.env.DEBUG_LOOKUP) console.log("[lookup] ?", crate, read.map((row: any) => row.path).find((path: string) => !existsSync(located(path, snapshot))) ?? read.length); continue;}
  const roots = [{path: snapshot, token: "@@semio-ws@@", preferred: true}, {path: cwd, token: "@@semio-cwd@@", preferred: true}];
  const environment: Record<string, string> = {SEMIO_COMPILER_RESOURCE_ROOT: "/any/value"};
  for (const row of entries[0]!.entry.environment) if (row.name !== "SEMIO_COMPILER_RESOURCE_ROOT" && row.value !== null) environment[row.name] = row.value;
  const reasons = new Set<string>();
  const hit = lookupUnitV1(scratch!, key, {cwd, laneRoot: undefined, roots, environment, stampDirectory: undefined, onMiss: (reason: string) => reasons.add(reason)});
  if (!hit) {add("MISS " + [...reasons].sort().join("+"), crate); continue;}
  const then = entries.filter(row => row.at < Number(to)).at(0) ?? entries.at(-1)!;
  add(outputs(hit) === outputs(then.entry) ? "hit, the run's bytes" : "hit, OTHER BYTES than the run's (" + outputs(hit) + " instead of " + outputs(then.entry) + ")", crate);
  if (crate.endsWith("durable_group_wire") || crate.endsWith("plugin_decl_views")) console.log("[lookup]", crate, key.slice(0, 8), "->", outputs(hit));
}
console.log("[lookup] units", units.size);
for (const [verdict, crates] of [...tally].sort()) console.log("[lookup]", crates.length, verdict, verdict.startsWith("hit, the") || verdict.startsWith("skipped") ? "" : [...new Set(crates)].slice(0, 20).join(" "));
rmSync(scratch!, {recursive: true, force: true});
process.exit(0);
