// 🛂️ Reads the source closure of every nest crate with the build tool's own reader, before a component build does. Needs no lock and compiles nothing. Usage (cwd: a source tree): bun <this file>; exits 1 on a refusal.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd(), native = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build";
const load = (path) => import(pathToFileURL(join(root, path)).href);
const { readRustSourceClosureV1 } = await load(`${native}/📥️source/🟦️.ts`);
const manifests = (folder) => readdirSync(folder, { withFileTypes: true }).flatMap((row) => row.isDirectory() ? ["node_modules", "target", "🗑️generated"].includes(row.name) ? [] : manifests(join(folder, row.name)) : row.name === "Cargo.toml" ? [join(folder, row.name)] : []);
const cfg = ['test', 'target_arch="aarch64"', 'target_os="macos"', 'target_family="unix"', 'target_pointer_width="64"', 'target_endian="little"', 'panic="unwind"'];
let refused = 0, total = 0;
const folders = process.argv.length > 2 ? process.argv.slice(2) : ["✏️s/🔌️plugins/🪺️nest", "🌎️hub/🧩️compositions/🪺️nest"];
for (const manifest of folders.flatMap((folder) => manifests(join(root, folder)))) {
  const text = readFileSync(manifest, "utf8"), name = /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/ms.exec(text)?.[1], path = /^\[lib\][^[]*?^path\s*=\s*"([^"]+)"/ms.exec(text)?.[1];
  if (!name || !path) continue;
  total++;
  const read = async (file) => existsSync(file) ? readFileSync(file) : null;
  try {
    const files = await readRustSourceClosureV1([join(dirname(manifest), path)], root, cfg, read, { manifestDirectory: dirname(manifest), generated: () => undefined });
    const sum = (kind) => files.filter((row) => row.kind === kind).reduce((all, row) => all + row.bytes, 0), sources = files.filter((row) => row.kind === "source");
    console.log(name, `${sources.length} files`, `${sum("source")} bytes`, `${sources.reduce((all, row) => all + row.activeLines, 0)} lines`, `${sum("embedded")} embedded bytes`);
  } catch (error) {
    refused++;
    console.log("REFUSED", name, relative(root, manifest), error.message);
  }
}
console.log(`${total} crates read, ${refused} refused`);
process.exit(refused ? 1 : 0);
