import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd(), base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/";
const read = async (path: string) => { try { return await readFile(path); } catch (e) { if ((e as NodeJS.ErrnoException).code === "ENOENT") return null; throw e; } };
const host = ['unix','target_arch="aarch64"','target_os="macos"','target_family="unix"','target_endian="little"','target_pointer_width="64"','panic="unwind"'];
test("host test and Wasm source bounds retain the member receipt laws", async () => {
 const db = new Database(":memory:");
 try {
  const within = db.query("SELECT ?1 <= 262144 AND ?2 <= 32 AND ?3 <= 4000 AS admitted");
  for (const [part,cfg] of [["",[...host,"test","debug_assertions"]],["🪢️members/",[...host,"test","debug_assertions"]],["",['target_arch="wasm32"','target_os="wasi"','target_family="wasm"','target_endian="little"','target_pointer_width="32"','panic="abort"']]] as const) {
   const path = resolve(base, part, "📦️packages/🦀️rust/Cargo.toml"), dir=dirname(path), manifest=Bun.TOML.parse((await read(path))!.toString());
   const sources = await readRustSourceClosureV1([resolve(dir,manifest.lib.path)],root,cfg,read,{manifestDirectory:dir,generated(){}});
   const counts=rustSourceCountsV1(sources);
   expect(within.get(counts.bytes,counts.files,counts.lines)).toEqual({admitted:1});
   if (part) expect(sources.some(row => row.path.endsWith("🧪️archive-member-byte-references.rs"))).toBe(true);
  }
 } finally { db.close(); }
});
