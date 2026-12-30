import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(),owner=resolve(root,"✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session"),manifest=resolve(owner,"📦️packages/🦀️rust/Cargo.toml");
const cfg=["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>`target_has_atomic=${n}`)];
const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
for(const row of inputs as any){if(!String(row.path??"").endsWith(".rs"))continue;const path=String(row.path),bytes=readFileSync(path);console.log(JSON.stringify({path:relative(owner,path),lines:bytes.toString("utf8").split("\n").length-1,bytes:bytes.length}));}
