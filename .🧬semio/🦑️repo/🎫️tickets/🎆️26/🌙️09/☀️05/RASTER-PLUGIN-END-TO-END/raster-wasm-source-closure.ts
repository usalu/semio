import {readFile} from 'node:fs/promises';
import {resolve,dirname} from 'node:path';
import {readRustSourceClosureV1,rustSourceCountsV1} from '/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
const root=process.cwd();
const cfg=['target_arch=wasm32','target_os=wasi','target_env=p2','target_family=wasm','target_pointer_width=32','target_endian=little','target_vendor=unknown','panic=abort','feature=default'];
for(const entry of process.argv.slice(2)){try{const inputs=await readRustSourceClosureV1([entry],root,cfg,async p=>{try{return await readFile(p)}catch(e){if(e.code==='ENOENT')return null;throw e;}},{manifestDirectory:resolve(dirname(entry),'📦️packages/🦀️rust'),generated:()=>{},compilerGenerated:()=>{}},undefined,false);console.log(JSON.stringify({entry,counts:rustSourceCountsV1(inputs),inputs:inputs.filter(x=>x.kind==='source').map(({path,bytes,activeLines})=>({path,bytes,activeLines}))}));}catch(e){console.log(JSON.stringify({entry,error:String(e)}))}}
