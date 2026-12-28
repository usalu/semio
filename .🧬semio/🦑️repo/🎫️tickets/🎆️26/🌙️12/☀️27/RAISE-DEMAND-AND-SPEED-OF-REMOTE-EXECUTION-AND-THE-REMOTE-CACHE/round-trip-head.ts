// nice bun round-trip-head.ts <workspace root> — ten single requests of each kind, one at a time: HEAD without lease, HEAD with lease, DELETE of that lease.
import {join} from "node:path";
import {randomBytes} from "node:crypto";
const root=process.argv[2]!,library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),base=join(library,"🏗️build/🌐️remote-execution");
const {httpRemoteExecutionContentV1}=await import(join(base,"🗄️content/🟦️.ts"));
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(join(library,"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts"));
const cache=resolveRemoteCacheV1(process.env,{root}),content=httpRemoteExecutionContentV1({endpoint:cache.contract.endpoint,token:cache.token,fetch:remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root,shortLived:true})});
const instance=cache.contract.instance,journal=JSON.parse(await Bun.file(join(root,".cache/f/sidecars/build-scheduler.operations.json")).text()).operations;
const hash=journal[0].action.hash,lease=`input:probe-${randomBytes(16).toString("hex")}` as const,rows:Record<string,number[]>={};
const timed=async(name:string,run:()=>Promise<unknown>)=>{const began=performance.now();await run();(rows[name]??=[]).push(performance.now()-began);};
for(let index=0;index<10;index++){
 await timed("HEAD without lease",()=>content.has(instance,hash));
 await timed("HEAD with lease",()=>content.has(instance,hash,undefined,lease));
 await timed("DELETE lease",()=>content.release!(instance,[hash],lease));
}
for(const [name,list] of Object.entries(rows)){list.sort((a,b)=>a-b);console.log(`${name}\tn ${list.length}\tp50 ${list[5]!.toFixed(0)} ms\tmax ${list.at(-1)!.toFixed(0)} ms`);}
process.exit(0);
