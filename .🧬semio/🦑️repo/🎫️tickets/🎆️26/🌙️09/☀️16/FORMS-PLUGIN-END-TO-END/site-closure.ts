/** 🕸️ The real inputs of a crate in a frozen copy, without cargo: its path-dependency closure from the manifests, the locked rows it reaches and the files each library and build unit reads.
 * `site-closure.ts list <app> <crate folder>` | `tree <app> <out folder> <name>=<crate folder>…` | `diff <a> <b> <crate folder>` | `take <from> <to> <crate folder> <kept crate folder> [apply] [keep=<file>…]` */
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

export type Crate = Readonly<{ name: string; directory: string; features: ReadonlySet<string> }>;
const toml = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));

function workspaceOf(app: string, directory: string): string {
  const declared = toml(join(app, directory, "Cargo.toml")).package?.workspace;
  if (declared) return join(directory, declared);
  for (let at = directory; ; at = dirname(at)) if (existsSync(join(app, at, "Cargo.toml")) && toml(join(app, at, "Cargo.toml")).workspace) return at;
}

/** 🕸️ Every local crate a root reaches through normal, build and target dependencies, with the features those edges and its own table turn on. */
export function closure(app: string, root: string): Map<string, Crate> {
  const manifests = new Map<string, any>(), features = new Map<string, Set<string>>(), pending: [string, string[]][] = [[root, ["default"]]];
  while (pending.length) {
    const [directory, requested] = pending.pop()!;
    const manifest = manifests.get(directory) ?? manifests.set(directory, toml(join(app, directory, "Cargo.toml"))).get(directory)!;
    const enabled = features.get(directory) ?? features.set(directory, new Set()).get(directory)!;
    const fresh = !enabled.has("\0seen"), before = enabled.size, forwarded = new Map<string, Set<string>>(), optional = new Set<string>();
    enabled.add("\0seen");
    const queue = [...requested];
    while (queue.length) {
      const feature = queue.pop()!;
      if (feature.startsWith("dep:")) { optional.add(feature.slice(4)); continue; }
      if (feature.includes("/")) { const [name, inner] = feature.split("/") as [string, string]; optional.add(name.replace("?", "")); (forwarded.get(name.replace("?", "")) ?? forwarded.set(name.replace("?", ""), new Set()).get(name.replace("?", ""))!).add(inner); continue; }
      if (enabled.has(feature) || (feature === "default" && !manifest.features?.default)) continue;
      enabled.add(feature);
      queue.push(...(manifest.features?.[feature] ?? []));
      if (!manifest.features?.[feature]) optional.add(feature);
    }
    if (!fresh && enabled.size === before && !forwarded.size && !optional.size) continue;
    const workspace = workspaceOf(app, directory), shared = toml(join(app, workspace, "Cargo.toml")).workspace?.dependencies ?? {};
    const tables = [manifest, ...Object.values(manifest.target ?? {})].flatMap((table: any) => [table.dependencies, table["build-dependencies"]]).filter(Boolean);
    for (const table of tables) for (const [name, spec] of Object.entries<any>(table)) {
      const inherited = spec?.workspace ? shared[name] : undefined, own = typeof spec === "string" ? { version: spec } : spec, base = typeof inherited === "string" ? { version: inherited } : inherited;
      if (own.optional && !optional.has(name) && !enabled.has(name)) continue;
      const path = own.path ? join(directory, own.path) : base?.path ? join(workspace, base.path) : undefined;
      if (!path) continue;
      const wanted = [...(base?.features ?? []), ...(own.features ?? []), ...(forwarded.get(name) ?? []), ...(own["default-features"] === false || base?.["default-features"] === false ? [] : ["default"])];
      const known = features.get(path);
      if (!known || wanted.some(feature => !known.has(feature))) pending.push([path, wanted]);
    }
  }
  return new Map([...features].map(([directory, enabled]) => [directory, { name: manifests.get(directory).package.name, directory, features: new Set([...enabled].filter(feature => feature !== "\0seen")) }]));
}

function files(root: string, at = ""): string[] {
  return readdirSync(join(root, at), { withFileTypes: true }).flatMap(entry => ["node_modules", "target", ".cache", ".🧾️store", "🧪️tests", ".DS_Store", "dist"].includes(entry.name) ? [] : entry.isDirectory() ? files(root, join(at, entry.name)) : [join(at, entry.name)]);
}

/** 📚️ The files the given crates compile: manifests, every file the admission's closure reader reaches from library and build units with features on and off, and for a crate with a build script its whole module folder, which the script may read. */
export async function sources(app: string, crates: Iterable<Crate>): Promise<Set<string>> {
  const reader = await import(join(app, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
  const limits = await import(join(app, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
  const cfg = (args: string[]) => execFileSync("rustc", ["--print", "cfg", ...args], { encoding: "utf8", cwd: app }).trim().split("\n").map(line => line.replace(/="(.*)"$/u, "=$1")).filter(line => line !== "debug_assertions");
  const targets = [cfg([]), cfg(["--target", "wasm32-wasip2", "-C", "panic=abort"]), cfg(["--target", "wasm32-unknown-unknown"])];
  const read = async (path: string) => { try { const file = resolve(app, path); return statSync(file).isFile() ? new Uint8Array(readFileSync(file)) : null; } catch { return null; } };
  const found = new Set<string>(), seen = new Set<string>();
  for (const crate of crates) {
    const manifest = join(crate.directory, "Cargo.toml");
    found.add(manifest);
    const described = limits.limitsReadCrateV1(app, manifest);
    if (!described) throw Error(`unreadable manifest ${manifest}`);
    const units = described.entries.filter((entry: any) => entry.kind === "lib" || entry.kind === "build");
    if (units.some((entry: any) => entry.kind === "build")) for (const path of files(app, crate.directory.replace(/\/📦️packages\/🦀️rust$/u, ""))) found.add(path);
    for (const entry of units) for (const target of targets) for (const on of [[...crate.features], []]) {
      const flags = [...target, ...on.map(feature => "feature=" + feature)], key = entry.path + flags.join();
      if (seen.has(key)) continue;
      seen.add(key);
      const inputs = await reader.readRustSourceClosureV1([entry.path], app, flags, read, { manifestDirectory: resolve(app, crate.directory), generated: () => undefined, compilerGenerated: () => undefined });
      for (const input of inputs) found.add(relative(app, resolve(app, input.path)));
    }
  }
  return found;
}

/** 🔒️ The locked rows a crate reaches, as comparable text. */
export function locked(app: string, directory: string): readonly string[] {
  const packages: any[] = toml(join(app, workspaceOf(app, directory), "Cargo.lock")).package, seen = new Map<string, string>(), pending = [toml(join(app, directory, "Cargo.toml")).package.name as string];
  while (pending.length) {
    const [name, version] = pending.pop()!.split(" ");
    for (const row of packages.filter(row => row.name === name && (!version || row.version === version))) {
      const key = `${row.name} ${row.version}`;
      if (!seen.has(key)) { seen.set(key, JSON.stringify(row)); pending.push(...(row.dependencies ?? [])); }
    }
  }
  return [...seen.keys()].sort().map(key => seen.get(key)!);
}

/** 🔍️ Every way the inputs of one crate differ between two trees. */
export async function differences(a: string, b: string, directory: string): Promise<string[]> {
  const left = await sources(a, closure(a, directory).values()), right = await sources(b, closure(b, directory).values()), found: string[] = [];
  for (const path of new Set([...left, ...right])) {
    if (!left.has(path) || !right.has(path)) found.push(`only ${left.has(path) ? "here" : "there"}: ${path}`);
    else if (!readFileSync(join(a, path)).equals(readFileSync(join(b, path)))) found.push(`differs: ${path}`);
  }
  const profile = (app: string) => JSON.stringify(toml(join(app, workspaceOf(app, directory), "Cargo.toml")).profile ?? {});
  if (profile(a) !== profile(b)) found.push("differs: workspace profiles");
  const here = new Set(locked(a, directory)), there = new Set(locked(b, directory));
  for (const row of here) if (!there.has(row)) found.push(`lock only here: ${JSON.parse(row).name}`);
  for (const row of there) if (!here.has(row)) found.push(`lock only there: ${JSON.parse(row).name}`);
  return found.sort();
}

/** 📥️ Brings one crate's inputs from another tree into this one, unless a file the kept crate compiles would change. Workspace members and dependencies are only ever added. */
export async function take(from: string, to: string, directory: string, kept: string, apply: boolean, held: ReadonlySet<string> = new Set()): Promise<void> {
  const wanted = await sources(from, closure(from, directory).values()), guarded = await sources(to, closure(to, kept).values());
  const changed = [...wanted].filter(path => !existsSync(join(to, path)) || !readFileSync(join(from, path)).equals(readFileSync(join(to, path))))
    .filter(path => !held.has(path)).sort();
  const clash = changed.filter(path => guarded.has(path));
  for (const path of changed) console.log(`${existsSync(join(to, path)) ? "change" : "add"} ${path}`);
  if (clash.length) { console.log(`REFUSED, the kept crate compiles:\n${clash.join("\n")}`); process.exit(3); }
  const workspace = workspaceOf(from, directory), manifest = join(workspace, "Cargo.toml");
  let text = readFileSync(join(to, manifest), "utf8");
  const members = new Set<string>(toml(join(to, manifest)).workspace.members), added = [...closure(from, directory).keys()].filter(crate => workspaceOf(from, crate) === workspace).map(crate => relative(workspace, crate)).filter(crate => !members.has(crate));
  if (added.length) text = text.replace(/^members\s*=\s*\[\n/mu, head => head + added.map(crate => `    "${crate}",\n`).join(""));
  const have = toml(join(to, manifest)).workspace.dependencies ?? {}, lines = readFileSync(join(from, manifest), "utf8").split("\n");
  const missing = Object.keys(toml(join(from, manifest)).workspace.dependencies ?? {}).filter(name => !(name in have)).map(name => lines.find(line => line.startsWith(`${name} `) || line.startsWith(`${name}=`))).filter((line): line is string => !!line);
  console.log(`workspace members added: ${added.length}, dependencies added: ${missing.length}`);
  if (!apply) return;
  for (const path of changed) { mkdirSync(dirname(join(to, path)), { recursive: true }); copyFileSync(join(from, path), join(to, path)); }
  if (missing.length) text = text.replace(/^\[workspace\.dependencies\]\n/mu, head => head + missing.join("\n") + "\n");
  writeFileSync(join(to, manifest), text);
}

if (import.meta.main) {
  const [mode, a, b, ...rest] = process.argv.slice(2);
  if (mode === "list") for (const crate of closure(a!, b!).values()) console.log(`${crate.name} ${crate.directory}`);
  else if (mode === "tree") {
    mkdirSync(b!, { recursive: true });
    for (const row of rest) {
      const [name, directory] = row.split("=") as [string, string], crates = closure(a!, directory);
      writeFileSync(join(b!, `${name}.tree`), [...crates.values()].map(crate => `${crate.name} v0 (${join(a!, crate.directory)})|${[...crate.features].join(",")}`).join("\n") + "\n");
      console.log(`${name}: ${crates.size} local crates`);
    }
  } else if (mode === "take") await take(a!, b!, rest[0]!, rest[1]!, rest.includes("apply"), new Set(rest.filter(word => word.startsWith("keep=")).map(word => word.slice(5))));
  else if (mode === "diff") for (const line of await differences(a!, b!, rest[0]!)) console.log(line);
  else throw Error("site-closure.ts list|tree|diff|take");
}
