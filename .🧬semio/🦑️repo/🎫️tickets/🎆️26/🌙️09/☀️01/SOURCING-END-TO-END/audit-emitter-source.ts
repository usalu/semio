import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseTomlV1 } from "../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🪶️portable/📄️toml/🟦️.ts";

type Dependency = string | { path?: string; workspace?: boolean };
type Dependencies = Readonly<Record<string, Dependency>>;
type DependencyOwner = { dependencies?: Dependencies; "build-dependencies"?: Dependencies };
type Manifest = DependencyOwner & {
  package?: { workspace?: string; build?: string | false };
  workspace?: { dependencies?: Dependencies };
  target?: Record<string, DependencyOwner>;
  lib?: { path?: string };
  bin?: { path?: string }[];
};

const workspace = process.cwd();
const source = resolve(process.argv[2] ?? workspace);
const nativeBuild = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build";
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(pathToFileURL(join(workspace, nativeBuild, "📥️source/🟦️.ts")).href);
const platforms = { darwin: "macos", linux: "linux", win32: "windows" } as const;
const arches = { arm64: "aarch64", x64: "x86_64" } as const;
const target = platforms[process.platform as keyof typeof platforms];
const arch = arches[process.arch as keyof typeof arches];
if (!target || !arch) throw new Error(`Unsupported audit platform ${process.platform}-${process.arch}`);
const cfg = [target === "windows" ? "windows" : "unix", `target_os="${target}"`, `target_arch="${arch}"`, "debug_assertions"];
const entry = join(source, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml");
const queue = [entry];
const seen = new Set<string>();
const cache = new Map<string, Manifest>();
const findings = new Set<string>();
const analysis = createRustSourceAnalysisV1();

const bytes = async (path: string) => {
  try { return await readFile(path); }
  catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
};
const manifestAt = async (path: string) => {
  if (!cache.has(path)) cache.set(path, parseTomlV1(await readFile(path, "utf8")) as Manifest);
  return cache.get(path)!;
};
const workspaceManifest = async (directory: string, document: Manifest) => {
  if (document.package?.workspace !== undefined) return join(directory, document.package.workspace, "Cargo.toml");
  for (let ancestor = directory; ancestor.startsWith(source); ancestor = dirname(ancestor)) {
    const candidate = join(ancestor, "Cargo.toml");
    if (await bytes(candidate) && (await manifestAt(candidate)).workspace) return candidate;
    if (ancestor === source) break;
  }
};

let units = 0;
let skipped = 0;
for (const path of queue) {
  if (seen.has(path)) continue;
  seen.add(path);
  if (!await bytes(path)) { findings.add(`Missing manifest ${relative(source, path)}`); continue; }
  const document = await manifestAt(path);
  const directory = dirname(path);
  const work = await workspaceManifest(directory, document);
  const inherited = work ? (await manifestAt(work)).workspace?.dependencies : undefined;
  for (const owner of [document, ...Object.values(document.target ?? {})]) {
    for (const table of [owner.dependencies, owner["build-dependencies"]]) {
      for (const [name, declared] of Object.entries(table ?? {})) {
        const fromWorkspace = typeof declared === "object" && declared.workspace === true;
        const dependency = fromWorkspace ? inherited?.[name] : declared;
        if (typeof dependency === "object" && dependency.path) queue.push(resolve(fromWorkspace && work ? dirname(work) : directory, dependency.path, "Cargo.toml"));
      }
    }
  }
  const paths = [document.lib?.path ?? "src/lib.rs", ...(path === entry ? document.bin?.flatMap(bin => bin.path ?? []) ?? [] : [])];
  if (document.package?.build !== false) paths.push(document.package?.build ?? "build.rs");
  for (const unit of paths) {
    const file = join(directory, unit);
    if (!await bytes(file)) continue;
    units++;
    try { await readRustSourceClosureV1([file], source, cfg, bytes, { manifestDirectory: directory, generated() {}, compilerGenerated() {} }, analysis, false); }
    catch (error) {
      const fault = error as { key?: string; values?: unknown };
      if (fault.key?.endsWith("source.missing-input") || fault.key?.endsWith("source.unresolved-module")) findings.add(`${fault.key} ${JSON.stringify(fault.values)}`);
      else skipped++;
    }
  }
}
for (const finding of findings) console.log(finding);
console.log(`Checked ${seen.size} local manifests and ${units} source units with base target cfg, ${skipped} other source diagnostics`);
process.exitCode = Number(findings.size > 0);
