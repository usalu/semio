import { resolve, dirname } from "node:path";
import { plannedEdits } from "./compose-cnc-router-slot-full.mjs";

const {createRustSourceAnalysisV1,readRustSourceClosureV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const root=process.cwd();
const artifacts="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const overlay=new Map(plannedEdits.map(([path,,after])=>[resolve(path),typeof after==="string"?new TextEncoder().encode(after):after]));
const read=async path=>{
    const value=overlay.get(resolve(path));
    if(value) return value;
    const file=Bun.file(path);
    return await file.exists()?new Uint8Array(await file.arrayBuffer()):null;
};
const native=['target_arch="aarch64"','target_os="macos"','target_family="unix"','target_env=""','target_pointer_width="64"','target_endian="little"','panic="unwind"'];
const wasm=['target_arch="wasm32"','target_os="wasi"','target_family="wasm"','target_env="p2"','target_pointer_width="32"','target_endian="little"','panic="abort"'];
const changedRust=new Set(plannedEdits.filter(([file])=>file.endsWith(".rs")||file.endsWith(".json")||file.endsWith(".ts")).map(([p])=>resolve(p)));
for(const local of new Bun.Glob("**/Cargo.toml").scanSync(artifacts)){
    const manifest=resolve(artifacts,local), directory=dirname(manifest), contents=Bun.TOML.parse(await Bun.file(manifest).text());
    if(!contents.lib?.path) continue;
    const profiles=[["native",native,contents.lib.path],["wasm",wasm,contents.lib.path],["native-test",[...native,"test"],contents.lib.path]];
    for(const test of contents.test??[]) if(/machine_replay|panels_workshop|editor_unit|inferences_unit/.test(test.name)) profiles.push([test.name,native,test.path]);
    for(const [target,cfg,path] of profiles){
        const sources=await readRustSourceClosureV1([resolve(directory,path)],root,cfg,read,{manifestDirectory:directory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
        if(!sources.some(item=>changedRust.has(resolve(root,item.path)))) continue;
        const bytes=sources.reduce((sum,item)=>sum+item.bytes,0), lines=sources.reduce((sum,item)=>sum+item.activeLines,0);
        const row={package:contents.package.name,target,bytes,lines,files:sources.length};
        console.log(JSON.stringify(row));
        if(bytes>262144||lines>4000) process.exitCode=1;
    }
}
