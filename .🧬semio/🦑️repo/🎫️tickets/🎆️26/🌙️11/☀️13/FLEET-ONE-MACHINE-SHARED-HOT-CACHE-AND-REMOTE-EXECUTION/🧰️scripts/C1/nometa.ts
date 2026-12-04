import {readdirSync,existsSync,statSync} from "node:fs";
import {heapSize} from "bun:jsc";
const B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const {readRemoteCacheReferencesV1}=await import(B+"/🌐️remote-cache/🏷️retention/🟦️.ts");
const {parseRemoteCacheActionResultV1}=await import(B+"/🌐️remote-cache/🔬️action-result/🟦️.ts");
const {createCasStoreV1,casRootV1}=await import(B+"/🗄️cas/🗃️store/🟦️.ts");
const host=createCasStoreV1({root:casRootV1(process.env as never)});
const root="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1";
let without=0,total=0,sample:string[]=[];
for(const p of ["00","01","02"])for(const ns of ["main","semio"]){const d=`${root}/${ns}/ac/${p}`;if(!existsSync(d))continue;for(const f of readdirSync(d)){total++;if(!existsSync(`${root}/.meta/${ns}/ac/${p}/${f}.json`)){without++;if(sample.length<40)sample.push(`${d}/${f}`);}}}
console.log({total,without});
let sum=0,max=0,ms=0;const h0=heapSize();const kept:unknown[]=[];
for(const path of sample){const t=performance.now();const refs=await readRemoteCacheReferencesV1(path,"ac",parseRemoteCacheActionResultV1,async tree=>{const e=await host.get(tree.hash);return e&&e.size<=16*1048576?host.read(tree.hash):undefined;});ms+=performance.now()-t;sum+=refs.length;max=Math.max(max,refs.length);kept.push(refs);}
console.log({n:sample.length,meanRefs:sum/sample.length,max,msPerEntry:ms/sample.length,heapDeltaKB:(heapSize()-h0)/1024});
