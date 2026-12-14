import { readdir, readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { parse } from "smol-toml";

const root = process.cwd();
const renderer = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine", "🎯️targets/🧊️wgpu");
const { readRustSourceClosureV1, createRustSourceAnalysisV1 } = await import(resolve(root,
  "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const wasm = ["target_os=unknown", "target_arch=wasm32", "target_family=wasm", "target_pointer_width=32", "target_endian=little"];
const host = ["unix", "target_os=macos", "target_arch=aarch64", "target_family=unix", "target_pointer_width=64", "target_endian=little"];
const args = process.argv.slice(2);
const focused = new Set(args.filter(arg => arg !== "--all-targets"));
const modes = focused.size || args.includes("--all-targets") ? { wasm, host, hostTest: ["test", ...host] } : { wasm };
const rows = [];
const failures = [];
const names = (await readdir(renderer, { withFileTypes: true })).filter(row => row.isDirectory()).map(row => row.name).sort();
for (const name of names) {
  const manifest = join(renderer, name, "📦️packages/🦀️rust/Cargo.toml");
  const source = await readFile(manifest, "utf8").catch(error => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (!source) continue;
  const document = parse(source);
  const pkg = document.package;
  const boundary = pkg?.metadata?.semio?.["rust-source-boundary"];
  const entry = document.lib?.path;
  if (!boundary || typeof entry !== "string" || (focused.size && !focused.has(pkg.name))) continue;
  for (const [mode, cfg] of Object.entries(modes)) {
    try {
      const files = await readRustSourceClosureV1([resolve(dirname(manifest), entry)], root, cfg,
        async path => {
          try { return await readFile(path); }
          catch (error) { if (error.code === "ENOENT") return null; throw error; }
        },
        { manifestDirectory: dirname(manifest), generated: () => undefined },
        createRustSourceAnalysisV1());
      const bytes = files.reduce((total, file) => total + file.bytes, 0);
      const lines = files.reduce((total, file) => total + file.activeLines, 0);
      const result = { crate: pkg.name, mode, files: files.length, bytes, lines };
      rows.push(result);
      if (files.length > boundary.maxSourceFiles || bytes > boundary.maxSourceBytes || lines > boundary.maxActiveLines) {
        failures.push({ ...result, boundary });
      }
    } catch (error) {
      failures.push({ crate: pkg.name, mode, manifest: relative(root, manifest), error: String(error) });
    }
  }
}
console.log(JSON.stringify({ checked: rows.length, failures, focused: focused.size ? rows : undefined }));
if (!rows.length || failures.length) process.exitCode = 1;
