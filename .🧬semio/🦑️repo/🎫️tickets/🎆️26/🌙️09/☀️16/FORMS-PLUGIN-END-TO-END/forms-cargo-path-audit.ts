/** 🔎 Traces declared local Cargo dependencies from the Forms guest manifest. */
import { existsSync as exists, readFileSync as read } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

type Dependency = string | {workspace?: boolean; path?: string};
type Sections = Record<string, Record<string, Dependency> | undefined>;
type Manifest = Sections & {
  package?: {workspace?: string};
  workspace?: {dependencies?: Record<string, Dependency>; members?: string[]};
  target?: Record<string, Sections>;
};

const workspace = process.cwd();
const inputs = new Map<string, Manifest>();
const kinds = ["dependencies", "build-dependencies", "dev-dependencies"];

function document(path: string): Manifest {
  const prior = inputs.get(path);
  if (prior) return prior;
  const parsed = Bun.TOML.parse(read(path, "utf8")) as Manifest;
  inputs.set(path, parsed);
  return parsed;
}

function owner(manifest: string, value: Manifest): string {
  const explicit = value.package?.workspace;
  if (explicit) return resolve(dirname(manifest), explicit, "Cargo.toml");
  if (value.workspace) return manifest;
  let folder = dirname(dirname(manifest));
  while (folder !== dirname(folder)) {
    const candidate = join(folder, "Cargo.toml");
    if (exists(candidate) && document(candidate).workspace) return candidate;
    folder = dirname(folder);
  }
  return manifest;
}

function* dependencies(manifest: string, includeDev: boolean): Generator<[string, string]> {
  const value = document(manifest);
  const owning = owner(manifest, value);
  for (const section of [value, ...Object.values(value.target ?? {})]) {
    for (const kind of includeDev ? kinds : kinds.slice(0, -1)) {
      for (const [name, local] of Object.entries(section[kind] ?? {})) {
        const inherited = typeof local !== "string" && local.workspace;
        const spec = inherited ? document(owning).workspace?.dependencies?.[name] : local;
        if (typeof spec === "object" && spec.path) yield [name, resolve(dirname(inherited ? owning : manifest), spec.path, "Cargo.toml")];
      }
    }
  }
}

function audit(entry: string, includeDev: boolean, expandWorkspace: boolean) {
  const visited = new Set<string>();
  const members = expandWorkspace ? document(entry).workspace?.members ?? [] : [];
  const base = dirname(entry);
  const queue: {path:string; chain:string[]}[] = [{path:entry,chain:[]}, ...members.flatMap(member => {
    const folders = /[*?\[]/u.test(member) ? [...new Bun.Glob(member).scanSync({cwd:base,onlyFiles:false})] : [member];
    return folders.map(folder => ({path:resolve(base,folder,"Cargo.toml"),chain:[folder]}));
  })];
  const scheduled = new Set(queue.map(row => row.path));
  const glTF: typeof queue = [];
  const missing: typeof queue = [];
  for (let cursor = 0; cursor < queue.length; cursor++) {
    const {path, chain} = queue[cursor]!;
    if (visited.has(path)) continue;
    visited.add(path);
    const reportPath = relative(workspace,path);
    if (reportPath.includes("🧊️gltf")) glTF.push({path:reportPath,chain});
    if (!exists(path)) { missing.push({path:reportPath,chain}); continue; }
    for (const [name, child] of dependencies(path,includeDev)) {
      if (scheduled.has(child)) continue;
      scheduled.add(child);
      queue.push({path:child,chain:[...chain,name]});
    }
  }
  return {includesDev:includeDev,expandedWorkspace:expandWorkspace,manifests:visited.size,glTFCount:glTF.length,glTF:glTF.slice(0,8),missing};
}

const entry = resolve(workspace,process.argv[2]!);
for (const includeDev of [false,true]) console.log(JSON.stringify(audit(entry,includeDev,process.argv[3] === "--workspace")));
