import{readFileSync}from"node:fs";import{nativeStorageStateV1,nativeStorageEventV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
let s=nativeStorageStateV1();const bad:Record<string,number>={};let n=0;
for(const l of readFileSync(process.argv[2]+"/storage-events.jsonl","utf8").trim().split("\n")){n++;const e=JSON.parse(l);try{s=nativeStorageEventV1(s,e,Number.MAX_SAFE_INTEGER);}catch(x){const k=e.type+": "+String((x as Error).message).slice(0,80);bad[k]=(bad[k]??0)+1;}}
console.log(n,bad);
import{nativeStorageUsedBytesV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
const ph:Record<string,number>={};for(const a of s.allocations)ph[a.phase+":"+a.kind]=(ph[a.phase+":"+a.kind]??0)+1;console.log(nativeStorageUsedBytesV1(s),ph);
