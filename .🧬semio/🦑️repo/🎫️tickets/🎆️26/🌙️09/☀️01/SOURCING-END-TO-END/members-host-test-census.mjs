import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd(), manifestPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📦️packages/🦀️rust/Cargo.toml";
const read = async path => { try { return await readFile(path); } catch (e) { if (e.code === "ENOENT") return null; throw e; } };
const manifest = Bun.TOML.parse((await read(manifestPath)).toString()); const dir = dirname(resolve(manifestPath));
const host = ['unix','target_arch="aarch64"','target_os="macos"','target_family="unix"','target_endian="little"','target_pointer_width="64"','panic="unwind"'];
for(const [name,cfg] of [["library",host],["test",[...host,"test","debug_assertions"]]]) {
 const files=await readRustSourceClosureV1([resolve(dir,manifest.lib.path)],root,cfg,read,{manifestDirectory:dir,generated(){}});
 console.log(JSON.stringify({name,...rustSourceCountsV1(files),inputs:files.filter(x=>x.kind==="source").map(({path,bytes})=>({path,bytes}))}));
}
