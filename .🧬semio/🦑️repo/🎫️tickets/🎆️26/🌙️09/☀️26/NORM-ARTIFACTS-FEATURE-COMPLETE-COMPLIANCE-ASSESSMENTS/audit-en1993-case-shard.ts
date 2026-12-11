/** 🧮 Validate the canonical native source closure of both EN 1993 mutation owners. */
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = process.cwd();
const { readRustSourceClosureV1 } = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const base = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
const cfg = ["target_arch=aarch64", "target_os=macos", "target_env=", "target_pointer_width=64", "unix", "debug_assertions", "panic=unwind"];
for (const shard of ["🪜️general-materials", "🧮️general-cases"]) {
  const rows = await readRustSourceClosureV1([resolve(base, shard, "🦀️.rs")], root, cfg, async path => await readFile(path).catch(error => error.code === "ENOENT" ? null : Promise.reject(error)));
  const bytes = rows.reduce((total, row) => total + row.bytes, 0);
  const lines = rows.reduce((total, row) => total + row.activeLines, 0);
  console.log(shard, rows.length, "files", bytes, "bytes", lines, "active lines");
  if (rows.length > 32 || bytes > 262144 || lines > 4000) throw new Error("native source closure exceeds ceiling");
}
