import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parse } from "smol-toml";

const root = resolve(process.argv[2] ?? ".");
const targets = {
  "wasm-release": ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'],
  "mac-prototype": ["unix", "debug_assertions", 'target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"'],
};
const target = process.argv[3] ?? "wasm-release";
if (!Object.hasOwn(targets, target) || process.argv.length > 4) throw Error("Select wasm-release or mac-prototype");
const owner = "🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l";
const manifest = resolve(root, owner, "📦️packages/🦀️rust/Cargo.toml");
const manifestDirectory = dirname(manifest);
const data = parse(await readFile(manifest, "utf8"));
const limits = data.package.metadata.semio["rust-source-boundary"];
const sourceBridge = resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const { readRustSourceClosureV1 } = await import(pathToFileURL(sourceBridge).href);
const inputs = await readRustSourceClosureV1([resolve(manifestDirectory, data.lib.path)], root, targets[target], async (path) => {
  try {
    return await readFile(path);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
}, { manifestDirectory });
const observed = inputs.reduce((total, input) => ({
  files: total.files + 1,
  bytes: total.bytes + input.bytes,
  activeLines: total.activeLines + input.activeLines,
}), { files: 0, bytes: 0, activeLines: 0 });
const fits = observed.files <= limits.maxSourceFiles && observed.bytes <= limits.maxSourceBytes && observed.activeLines <= limits.maxActiveLines;
console.log(JSON.stringify({ root, target, limits, observed, fits }, null, 2));
if (!fits) process.exitCode = 1;
