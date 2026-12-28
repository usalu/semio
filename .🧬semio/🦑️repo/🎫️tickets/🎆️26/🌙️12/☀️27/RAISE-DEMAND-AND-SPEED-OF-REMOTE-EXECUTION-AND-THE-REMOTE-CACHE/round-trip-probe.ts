// nice bun round-trip-probe.ts <workspace root> [repetitions] — times the store round trips of one offloaded unit; never submits an action, never writes an action result.
import {createHash,randomBytes} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import {homedir,loadavg,tmpdir} from "node:os";
const root=process.argv[2]!,repetitions=Number(process.argv[3]??5),library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),base=join(library,"🏗️build/🌐️remote-execution");
const {openOffloadSessionV1}=await import(join(base,"🚀️offload/🟦️.ts"));
const {httpRemoteExecutionContentV1}=await import(join(base,"🗄️content/🟦️.ts"));
const {collectOperationInputsV1}=await import(join(base,"🗓️scheduler/🔐️input-leases/🟦️.ts"));
const {cachedResultCompleteV1}=await import(join(base,"🗓️scheduler/🧾️cached-result/🟦️.ts"));
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(join(library,"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts"));
const stagedSource=join(homedir(),".local/share/semio/5a8-1-stage/tree",base.slice(root.length+1),"🗄️content/🟦️.ts");
const stagedCopy=join(tmpdir(),`semio-round-trip-content-${process.pid}.ts`);
writeFileSync(stagedCopy,readFileSync(stagedSource,"utf8").replace(/from "(\.[^"]*)"/gu,(_all,specifier)=>`from ${JSON.stringify(resolve(join(base,"🗄️content"),specifier))}`));
const {httpRemoteExecutionContentV1:stagedContentV1}=await import(stagedCopy);

const samples:Record<string,number[]>={},loads:number[]=[],errors:string[]=[];
const timed=async<T>(name:string,run:()=>Promise<T>|T):Promise<T|undefined>=>{const began=performance.now();try{const value=await run();(samples[name]??=[]).push(performance.now()-began);return value;}catch(error){errors.push(`${name}: ${String((error as Error).message).slice(0,160)}`);return undefined;}};

const environment=process.env;
const session=await timed("session open (first)",()=>openOffloadSessionV1({root:join(root,".cache/f/offload-test"),workspace:root,environment}));
if(!session||"decline" in session)throw Error(JSON.stringify(session??errors));
await timed("session open (memoised)",()=>openOffloadSessionV1({root:join(root,".cache/f/offload-test"),workspace:root,environment}));
const cache=resolveRemoteCacheV1(environment,{root}),endpoint=cache.contract.endpoint,instance=cache.contract.instance,token=cache.token;
const transport=(shortLived:boolean)=>remoteCacheFetchV1({...environment,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root,...shortLived?{shortLived:true}:{}});
const requests:number[]=[];
const counting=(inner:typeof fetch)=>(async(...a:Parameters<typeof fetch>)=>{const began=performance.now();try{return await inner(...a);}finally{requests.push(performance.now()-began);}}) as typeof fetch;
const client=httpRemoteExecutionContentV1({endpoint,token,fetch:counting(transport(true)),timeoutSeconds:60,retries:3});
const scheduler=httpRemoteExecutionContentV1({endpoint,token,fetch:transport(false),timeoutSeconds:60,retries:3});
const staged=stagedContentV1({endpoint,token,fetch:transport(true),timeoutSeconds:60,retries:3});

const journal=JSON.parse(readFileSync(join(root,".cache/f/sidecars/build-scheduler.operations.json"),"utf8")).operations as {action:{hash:string;size:number};platform:{name:string;value:string}[]}[];
const units=journal.filter(row=>row.platform.some(p=>p.name==="semio-offload-format"&&p.value==="argv-1")).slice(0,8);
const trees:{action:{hash:string;size:number};bytes:Uint8Array;digests:{hash:string;size:number}[];total:number}[]=[];
for(const unit of units){
 const bytes=await scheduler.read(instance,unit.action);if(!bytes)continue;
 const {digests}=await collectOperationInputsV1(scheduler,instance,unit.action,bytes);
 trees.push({action:unit.action,bytes,digests,total:digests.reduce((s:number,d:{size:number})=>s+d.size,0)});
}
if(trees.length===0)throw Error("no unit action in the journal");
trees.sort((a,b)=>Math.abs(a.total-190e6)-Math.abs(b.total-190e6));
const tree=trees[0]!;
console.log("trees",JSON.stringify(trees.map(t=>({action:t.action.hash.slice(0,12),blobs:t.digests.length,MB:+(t.total/1048576).toFixed(1)}))));
const local=tree.digests.map(d=>join(homedir(),".cache/semio/cas/v1/o",d.hash.slice(0,2),d.hash.slice(2))).filter(path=>existsSync(path));
const localBytes=local.reduce((s,path)=>s+statSync(path).size,0);
const synthetic=randomBytes(tree.total);
console.log("chosen",tree.action.hash.slice(0,12),"blobs",tree.digests.length,"MB",(tree.total/1048576).toFixed(1),"local plain files",local.length,"MB",(localBytes/1048576).toFixed(1));

for(let repetition=0;repetition<repetitions;repetition++){
 loads.push(loadavg()[0]!);
 const lease=`input:probe-${randomBytes(16).toString("hex")}` as const,hashes=tree.digests.map(d=>d.hash);
 await timed("hash input bytes in memory",()=>createHash("sha256").update(synthetic).digest("hex"));
 await timed("read and hash local input files",()=>{for(const path of local)createHash("sha256").update(readFileSync(path)).digest("hex");});
 await timed("healthz",async()=>{await (await fetch(endpoint+"/healthz")).text();});
 requests.length=0;
 await timed("client missing with lease, live (HEAD per blob)",async()=>{const absent=await client.missing(instance,tree.digests,undefined,lease);if(absent.length)errors.push(`live missing: ${absent.length} absent`);});
 (samples["one HEAD inside that"]??=[]).push(...requests);
 await timed("release, live (DELETE per blob)",()=>client.release!(instance,hashes,lease));
 await timed("missing with lease, 5a8 (one POST)",async()=>{const absent=await staged.missing(instance,tree.digests,undefined,lease);if(absent.length)errors.push(`5a8 missing: ${absent.length} absent`);});
 await timed("release, 5a8 (one POST)",()=>staged.release!(instance,hashes,lease));
 await timed("scheduler: read action",()=>scheduler.read(instance,tree.action));
 await timed("scheduler: cached result lookup",async()=>{const stored=await scheduler.readActionResult(instance,tree.action.hash);if(stored){const began=performance.now();await cachedResultCompleteV1(scheduler,instance,stored,AbortSignal.timeout(60000));(samples["scheduler: completeness check (hit)"]??=[]).push(performance.now()-began);}});
 await timed("scheduler: read action and all directory blobs",()=>collectOperationInputsV1(scheduler,instance,tree.action,tree.bytes));
 const blob=randomBytes(1<<20),digest={hash:createHash("sha256").update(blob).digest("hex"),size:blob.length},small=`input:probe-${randomBytes(16).toString("hex")}` as const;
 await timed("PUT 1 MB",()=>client.write(instance,digest,blob,undefined,small));
 await timed("GET 1 MB",()=>client.read(instance,digest));
 await timed("release 1 blob",()=>client.release!(instance,[digest.hash],small));
 console.log("repetition",repetition+1,"load",loadavg()[0]!.toFixed(1),new Date().toISOString());
}
const at=(list:number[],share:number)=>{const sorted=[...list].sort((a,b)=>a-b);return sorted[Math.min(sorted.length-1,Math.floor(sorted.length*share))]!;};
for(const [name,list] of Object.entries(samples))console.log(`${name}\tn ${list.length}\tp50 ${at(list,0.5).toFixed(0)} ms\tmax ${Math.max(...list).toFixed(0)} ms`);
console.log("load 1m min/max",Math.min(...loads).toFixed(1),Math.max(...loads).toFixed(1),"errors",JSON.stringify(errors));
process.exit(0);
