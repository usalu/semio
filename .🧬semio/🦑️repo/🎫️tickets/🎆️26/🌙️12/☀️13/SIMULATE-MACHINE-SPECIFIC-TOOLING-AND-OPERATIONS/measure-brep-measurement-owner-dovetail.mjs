import assert from "node:assert/strict";
import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {plannedEdits}=await import("./compose-tenoner-dowel-replay-owner.mjs");
const prefix=new Map(plannedEdits.map(([path,,after])=>[path,after]));
globalThis.brepEngineOwnerPrefix=prefix;
globalThis.dovetailKernelPrefix=prefix;
for(const stage of ["stage-brep-measurement-owner","stage-dovetail-capsule-kernel"]){
    for(const [path,before,after] of (await import("./"+stage+".mjs")).plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        prefix.set(path,after);
    }
}
const root="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/";
const cases=[["engine",root],["native registry",root+"🧠️native-registry/"],["solid transaction",root+"🧠️native-registry/🏗️solid-transaction/"]];
const config={
    "native tests":['target_arch="aarch64"','target_os="macos"','target_family="unix"','target_env=""','target_pointer_width="64"','target_endian="little"','panic="unwind"','test'],
    "guest":['target_arch="wasm32"','target_os="wasi"','target_family="wasm"','target_env="p2"','target_pointer_width="32"','target_endian="little"','panic="abort"'],
};
const absolute=new Map([...prefix].map(([p,v])=>[resolve(p),v]));
const read=async p=>{
    const over=absolute.get(resolve(p));
    if(over!==undefined)return new TextEncoder().encode(over);
    const f=Bun.file(p);
    return await f.exists()?new Uint8Array(await f.arrayBuffer()):null;
};
const rows=[];
for(const [target,flags] of Object.entries(config)){
    for(const [name,path] of cases){
        const manifestDirectory=resolve(path+"📦️packages/🦀️rust");
        const roster=await readRustSourceClosureV1([resolve(path+"🦀️.rs")],process.cwd(),flags,read,{manifestDirectory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
        const counts=rustSourceCountsV1(roster);
        rows.push({name,target,...counts});
        assert(counts.files<=32&&counts.bytes<=262144&&counts.lines<=4000,JSON.stringify(rows.at(-1)));
    }
}
console.log(JSON.stringify(rows,null,2));
