/** 🧰️ Uses the native source crawler to survey authored Norm compiler inputs. */
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const source = join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(pathToFileURL(source).href);
const analysis = createRustSourceAnalysisV1();
const glob = new Bun.Glob("**/Cargo.toml");
const scope = ["✏️s/🔌️plugins/📕️norm", "🌎️hub/🧩️compositions/📕️norm"];
const selections = [
  ["target_arch=wasm32", "target_os=wasi", "target_env=p2", "target_vendor=unknown", "target_family=wasm", "target_pointer_width=32", "target_endian=little", "panic=abort"],
  ["target_arch=wasm32", "target_os=unknown", "target_env=", "target_vendor=unknown", "target_family=wasm", "target_pointer_width=32", "target_endian=little", "panic=abort"],
  ["target_arch=aarch64", "target_os=macos", "target_env=", "target_vendor=apple", "target_family=unix", "target_pointer_width=64", "target_endian=little", "unix", "panic=unwind"],
];
type Manifest = {
  package?: { name?: string; build?: string | boolean };
  lib?: { path?: string };
  bin?: { path?: string }[];
  features?: Record<string, string[]>;
};
const reader = (path: string) => readFile(path).catch((error: NodeJS.ErrnoException) => {
  if (error.code === "ENOENT" || error.code === "EISDIR") return null;
  throw error;
});

let inspected = 0;
const unavailable: Record<string, string> = {};
const limits: Record<string, { files: number; bytes: number; manifest: string }> = {};
for (const directory of scope) {
  for await (const path of glob.scan({ cwd: join(root, directory), absolute: true })) {
    const manifest = Bun.TOML.parse(await Bun.file(path).text()) as Manifest;
    const name = manifest.package?.name;
    if (!name) continue;
    const manifestDirectory = dirname(path);
    const entries = new Set([manifest.lib?.path ?? "src/lib.rs", ...(manifest.bin ?? []).map(bin => bin.path ?? "src/main.rs")]);
    if (manifest.package?.build !== false) entries.add(typeof manifest.package?.build === "string" ? manifest.package.build : "build.rs");
    const declaredDefault = (manifest.features?.default ?? []).filter(feature => Object.hasOwn(manifest.features ?? {}, feature));
    for (const candidate of entries) {
      const entry = resolve(manifestDirectory, candidate);
      if (!await Bun.file(entry).exists()) continue;
      inspected++;
      for (const platform of selections) {
        const compilerGenerated = new Set<string>();
        const cfg = [...platform, "debug_assertions", ...declaredDefault.map(feature => "feature=" + feature)];
        try {
          const inputs = await readRustSourceClosureV1([entry], root, cfg, reader, { manifestDirectory, generated: () => undefined, compilerGenerated: (path: string) => compilerGenerated.add(path) }, analysis, false);
          const files = inputs.length + compilerGenerated.size;
          const bytes = inputs.reduce((total: number, input: { bytes: number }) => total + input.bytes, 0);
          const key = name + " " + candidate;
          const observed = limits[key];
          if ((files >= 30 || bytes >= 230000) && (!observed || files > observed.files || bytes > observed.bytes)) {
            limits[key] = { files, bytes, manifest: relative(root, path) };
          }
        } catch (error) {
          unavailable[name + " " + candidate] = (error as Error).message;
        }
      }
    }
  }
}

console.log(JSON.stringify({ inspected, limits, unavailable }, null, 2));
