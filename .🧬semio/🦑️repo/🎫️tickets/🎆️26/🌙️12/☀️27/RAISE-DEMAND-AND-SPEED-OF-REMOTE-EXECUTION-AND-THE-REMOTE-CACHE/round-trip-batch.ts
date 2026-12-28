/** ⏱️ Compares one request per blob (32 at a time, as before 5a8) with the batched request of 5a8 on the live cache server, in turns under the same load: presence with a lease, and release of that lease. Uses leases of its own and releases them. Usage: nice bun round-trip-batch.ts <workspace root> */
import {randomBytes} from "node:crypto";
import {readdirSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
const root=process.argv[2]!,library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),store=join(homedir(),".cache/semio/cas/v1/o");
const {httpRemoteExecutionContentV1}=await import(join(library,"🏗️build/🌐️remote-execution/🗄️content/🟦️.ts")),{resolveRemoteCacheV1,remoteCacheFetchV1}=await import(join(library,"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts"));
const cache=resolveRemoteCacheV1(process.env,{root});let requests=0;
const real=remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root,shortLived:true}),counted=(...input:unknown[])=>{requests++;return (real as (...values:unknown[])=>Promise<Response>)(...input);};
const content=httpRemoteExecutionContentV1({endpoint:cache.contract.endpoint,token:cache.token,fetch:counted}),instance=cache.contract.instance;
const names:string[]=[];for(const first of readdirSync(store).filter(name=>name.length===2)){for(const name of readdirSync(join(store,first)).slice(0,2))names.push(first+name.split(".")[0]);if(names.length>=400)break;}
const wide=async(hashes:readonly string[],run:(hash:string)=>Promise<unknown>)=>{const queue=[...hashes];await Promise.all(Array.from({length:32},async()=>{for(let hash=queue.pop();hash!==undefined;hash=queue.pop())await run(hash);}));};
const rows=new Map<string,{ms:number[];requests:number}>(),timed=async(name:string,run:()=>Promise<unknown>)=>{requests=0;const began=performance.now();await run();const row=rows.get(name)??{ms:[],requests:0};row.ms.push(performance.now()-began);row.requests=requests;rows.set(name,row);};
const lease=()=>`input:probe-${randomBytes(16).toString("hex")}` as const;
for(let turn=0;turn<6;turn++)for(const size of [9,45,186]){
 const hashes=names.slice(turn*5,turn*5+size),single=lease(),batch=lease();
 const old=async()=>{await timed(`${size} present, one each`,()=>wide(hashes,hash=>content.has(instance,hash,undefined,single)));await timed(`${size} release, one each`,()=>wide(hashes,hash=>content.release!(instance,[hash],single)));};
 const now=async()=>{await timed(`${size} present, batch`,()=>content.missing(instance,hashes.map(hash=>({hash,sizeBytes:1})),undefined,batch));await timed(`${size} release, batch`,()=>content.release!(instance,hashes,batch));};
 if(turn%2)await old(),await now();else await now(),await old();
}
for(const [name,{ms,requests}] of rows){ms.sort((a,b)=>a-b);console.log(`${name.padEnd(26)} requests ${String(requests).padStart(3)}  p50 ${ms[3]!.toFixed(0).padStart(5)} ms  min ${ms[0]!.toFixed(0).padStart(5)}  max ${ms.at(-1)!.toFixed(0).padStart(5)}`);}
process.exit(0);
