import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(), b="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/";
for(const [kind,test,omit] of [["import",true,false],["import",true,true],["export",false,false],["export",true,false]] as const){
const manifest=resolve(b+(kind==="import"?"📥️import":"📤️export")+"/📦️packages/🦀️rust/Cargo.toml"), d=Bun.TOML.parse(await Bun.file(manifest).text()) as any,entry=resolve(dirname(manifest),d.lib.path);
const cfg=test?["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","proc_macro","test","debug_assertions"]:["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_vendor=unknown","target_pointer_width=32"];
cfg.push("target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(x=>"target_has_atomic="+x));
const rows=await readRustSourceClosureV1([entry],root,cfg,async p=>{let b;try{b=await readFile(p)}catch(e){if(e.code==="ENOENT")return null;throw e;}if(omit&&p.endsWith("✳️any/🦀️.rs")&&p.includes("⚡️epjson")){let s=b.toString();const old='#[cfg(test)]\n#[path = "🧪️tests/schedule-identity/🦀️.rs"]\nmod schedule_identity_tests;';if(!s.includes(old))throw Error("mount not found");b=Buffer.from(s.replace(old,""));}return b;},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}});console.log(JSON.stringify({kind,test,omit,counts:rustSourceCountsV1(rows)}));}
