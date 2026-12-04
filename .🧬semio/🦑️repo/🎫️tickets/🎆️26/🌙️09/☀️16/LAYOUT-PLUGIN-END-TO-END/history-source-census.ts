import {resolve,dirname} from "node:path";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs"),manifest=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/📦️packages/🦀️rust/Cargo.toml");
const {readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
for(const [id,cfg] of [["production",["feature=default","feature=deflate"]],["test",["test","feature=default","feature=deflate"]]] as const){
 try{const rows=await readRustSourceClosureV1([entry],root,cfg,async path=>Bun.file(path).arrayBuffer().then(value=>new Uint8Array(value),()=>null),{manifestDirectory:dirname(manifest),generated:()=>{}},undefined,false);console.log(JSON.stringify({id,files:rows.length,bytes:rows.reduce((n,row)=>n+row.bytes,0),lines:rows.reduce((n,row)=>n+row.activeLines,0),largest:rows.slice().sort((a,b)=>b.bytes-a.bytes).slice(0,8).map(({path,bytes})=>({path,bytes}))}));}catch(error){console.error(id,error);process.exitCode=1;}
}
