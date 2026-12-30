import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd(), base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
const read = async path => { try { return await readFile(path); } catch (e) { if (e.code === "ENOENT") return null; throw e; } };
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_family="wasm"', 'target_env="p2"', 'target_endian="little"', 'target_pointer_width="32"', 'panic="abort"'];
for (const path of [base + "📦️packages/🦀️rust/Cargo.toml", base + "📄️docs/🦠️envelope/📦️packages/🦀️rust/Cargo.toml"]) {
  const manifest = Bun.TOML.parse((await read(path)).toString());
  const dir = dirname(resolve(path));
  const files = await readRustSourceClosureV1([resolve(dir, manifest.lib.path)], root, cfg, read, { manifestDirectory: dir, generated() {} });
  const counts = rustSourceCountsV1(files);
  console.log(JSON.stringify({ package: manifest.package.name, ...counts, limits: manifest.package.metadata.semio["rust-source-boundary"] }));
}
