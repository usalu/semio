import {resolve,dirname} from "node:path";
const {readRustSourceClosureV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
for(const target of ["🦀️.rs","🕹️interaction/🦀️.rs"]){const entry=resolve(base+target),rows=await readRustSourceClosureV1([entry],process.cwd(),[],async p=>{let f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null},{manifestDirectory:dirname(entry)+"/📦️packages/🦀️rust",generated:()=>{}},undefined,false),bytes=rows.reduce((s,x)=>s+x.bytes,0);console.log(JSON.stringify({entry:target,files:rows.length,bytes,headroom:262144-bytes}));if(rows.length>32||bytes>262144)process.exitCode=1}
