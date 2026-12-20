import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

type Boundary = { maxSourceFiles: number; maxSourceBytes: number; maxActiveLines: number };
type Manifest = {
  workspace?: { members?: string[] };
  package?: { name: string; metadata?: { semio?: { "rust-source-boundary"?: Boundary } } };
  lib?: { path?: string };
  bin?: { path?: string }[];
};

const workspace = process.cwd();
const source = resolve(process.argv[2] ?? workspace);
const hub = join(source, "🌎️hub");
const nativeSource = join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source");
const { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(nativeSource, "🟦️.ts"));
const { cargoSourceBoundaryExcessV1 } = await import(join(nativeSource, "🎟️admission/🟦️.ts"));
const platform = ({ darwin: "macos", linux: "linux", win32: "windows" } as Record<string, string>)[process.platform];
const arch = ({ arm64: "aarch64", x64: "x86_64" } as Record<string, string>)[process.arch];
if (!platform || !arch) throw Error(`Unsupported audit platform ${process.platform}-${process.arch}`);
const cfg = [platform === "windows" ? "windows" : "unix", `target_os="${platform}"`, `target_arch="${arch}"`];
const manifestAt = async (path: string) => Bun.TOML.parse(await readFile(path, "utf8")) as Manifest;
const root = await manifestAt(join(hub, "Cargo.toml"));
if (!root.workspace?.members?.length) throw Error("Missing Hub Cargo workspace roster");
const read = async (path: string) => {
  try { return await readFile(path); }
  catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
};

const analysis = createRustSourceAnalysisV1();
let checked = 0;
let exceeded = 0;
let diagnostics = 0;
for (const member of root.workspace.members) {
  for await (const path of new Bun.Glob(`${member}/Cargo.toml`).scan({ cwd: hub })) {
    const manifest = await manifestAt(join(hub, path));
    const boundary = manifest.package?.metadata?.semio?.["rust-source-boundary"];
    if (!boundary) continue;
    const directory = dirname(join(hub, path));
    const targets = [manifest.lib?.path ?? "src/lib.rs", ...(manifest.bin?.flatMap(row => row.path ?? []) ?? [])];
    for (const target of targets) {
      const entry = join(directory, target);
      if (!await read(entry)) continue;
      checked++;
      try {
        const inputs = await readRustSourceClosureV1([entry], source, cfg, read, { manifestDirectory: directory, generated() {}, compilerGenerated() {} }, analysis, false);
        const counts = rustSourceCountsV1(inputs);
        const limits = cargoSourceBoundaryExcessV1({ version: 1, ...boundary }, counts);
        if (limits.length) {
          exceeded++;
          console.log(JSON.stringify({ crate: manifest.package?.name, target: relative(source, entry), limits, counts, boundary }));
        }
      } catch (error) {
        diagnostics++;
        console.log(JSON.stringify({ crate: manifest.package?.name, target: relative(source, entry), diagnostic: String(error) }));
      }
    }
  }
}
console.log(JSON.stringify({ checked, exceeded, diagnostics }));
process.exitCode = Number(exceeded > 0 || diagnostics > 0);
