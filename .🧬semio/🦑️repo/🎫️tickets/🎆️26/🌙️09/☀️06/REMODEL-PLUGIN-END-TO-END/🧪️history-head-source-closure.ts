import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const base = "🧰️framework/🛍️products/💻️os/🔨️modules";
const cfg = ['target_arch="wasm32"', 'target_os="unknown"', 'target_family="wasm"', 'target_pointer_width="32"', 'target_endian="little"', 'feature="deflate"'];
for (const owner of ["📡️spr/📜️history", "🔌️plugin/🗃️document", "🔌️plugin/🧵️instance/📄️docs/🦠️envelope"]) {
  const manifest = resolve(root, base, owner, "📦️packages/🦀️rust/Cargo.toml");
  const metadata = Bun.TOML.parse(await readFile(manifest, "utf8")) as {
    package: { name: string };
    lib: { path: string };
  };
  const entry = resolve(dirname(manifest), metadata.lib.path);
  const inputs = await readRustSourceClosureV1([entry], root, cfg, async source => {
    try { return await readFile(source); }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return null; throw error; }
  }, { manifestDirectory: dirname(manifest), generated: () => undefined }, undefined, false);
  console.log(JSON.stringify({ package: metadata.package.name, ...rustSourceCountsV1(inputs) }));
}
