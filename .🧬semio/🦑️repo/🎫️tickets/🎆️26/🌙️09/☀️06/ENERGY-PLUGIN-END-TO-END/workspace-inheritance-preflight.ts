/** 🧰️ Checks the workspace dependency paths that Cargo resolves before selecting a release package. */
import {readFile} from "node:fs/promises";
import {dirname, relative, resolve} from "node:path";

type Pin = string | {workspace?: boolean; path?: string; package?: string};
type Section = Partial<Record<"dependencies" | "build-dependencies" | "dev-dependencies", Record<string, Pin>>>;
type Manifest = Section & {
  package?: {name?: string; workspace?: string};
  workspace?: {members?: string[]; exclude?: string[]; dependencies?: Record<string, Pin>};
  target?: Record<string, Section>;
};

const root = resolve(process.argv[2] ?? "🌎️hub/Cargo.toml"), directory = dirname(root);
const manifests = new Map<string, Promise<Manifest>>();
const read = (file: string): Promise<Manifest> => {
  const cached = manifests.get(file);
  if (cached) return cached;
  const loaded = readFile(file, "utf8").then(text => Bun.TOML.parse(text) as Manifest);
  manifests.set(file, loaded);
  return loaded;
};
const workspace = (await read(root)).workspace;
if (!workspace?.members) throw Error(`Missing workspace members in ${root}`);

const files = new Set([root]);
const excludes = (workspace.exclude ?? []).map(pattern => new Bun.Glob(`${pattern}/Cargo.toml`));
const findings: string[] = [];
for (const member of workspace.members) {
  const pattern = `${member}/Cargo.toml`;
  const paths = /[*?\[\]{}]/u.test(member) ? [...new Bun.Glob(pattern).scanSync({cwd: directory})] : [pattern];
  if (!paths.length) findings.push(`no member manifest matching ${pattern}`);
  for (const path of paths) if (!excludes.some(glob => glob.match(path))) files.add(resolve(directory, path));
}

for (const file of files) {
  const checked = relative(directory, file);
  try {
    const manifest = await read(file);
    const owner = manifest.package?.workspace ? resolve(dirname(file), manifest.package.workspace, "Cargo.toml") : root;
    const inherited = (await read(owner)).workspace?.dependencies ?? {};
    for (const section of [manifest, ...Object.values(manifest.target ?? {})]) {
      for (const table of [section.dependencies, section["build-dependencies"], section["dev-dependencies"]]) {
        for (const [name, pin] of Object.entries(table ?? {})) {
          if (typeof pin === "string") continue;
          const dependency = pin.workspace ? inherited[name] : pin;
          if (!dependency) {
            findings.push(`${checked} inherits absent dependency ${name} from ${relative(directory, owner)}`);
          } else if (typeof dependency === "object" && dependency.path) {
            const target = resolve(dirname(pin.workspace ? owner : file), dependency.path, "Cargo.toml");
            if (!await Bun.file(target).exists()) findings.push(`${checked} resolves ${name} to absent ${relative(directory, target)}`);
          }
        }
      }
    }
  } catch (error) {
    findings.push(`${checked}: ${(error as Error).message}`);
  }
}

console.log(JSON.stringify({scanned: files.size, failures: [...new Set(findings)].sort()}, null, 2));
if (findings.length) process.exitCode = 1;
