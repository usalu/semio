// nice bun round-trip-tree-shape.ts <workspace root> — the directory levels and directory blobs of the input trees of the unit actions in the scheduler journal, and the time of each level read as the scheduler reads it.
import {join} from "node:path";
const root=process.argv[2]!,library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),base=join(library,"🏗️build/🌐️remote-execution");
const {httpRemoteExecutionContentV1}=await import(join(base,"🗄️content/🟦️.ts"));
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(join(library,"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts"));
const {decodeProtobufV1,REAPI_V1}=await import(join(base,"📡️wire/📦️protobuf/🟦️.ts"));
const cache=resolveRemoteCacheV1(process.env,{root}),content=httpRemoteExecutionContentV1({endpoint:cache.contract.endpoint,token:cache.token,fetch:remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root})}),instance=cache.contract.instance;
const sized=(d:{hash:string;size_bytes:number})=>({hash:d.hash,size:Number(d.size_bytes)});
const rows=JSON.parse(await Bun.file(join(root,".cache/f/sidecars/build-scheduler.operations.json")).text()).operations.filter((row:any)=>row.platform.some((p:{name:string;value:string})=>p.name==="semio-offload-format"&&p.value==="argv-1")).slice(0,8);
for(const row of rows){
 const bytes=await content.read(instance,row.action);if(!bytes)continue;
 let level=[sized(decodeProtobufV1(REAPI_V1.action,bytes).input_root_digest)],directories=0,files=0;const levels:number[]=[],times:number[]=[];
 while(level.length){
  const began=performance.now(),next:{hash:string;size:number}[]=[];
  const nodes=await Promise.all(level.map(async d=>decodeProtobufV1(REAPI_V1.directory,(await content.read(instance,d))!)));
  for(const node of nodes){files+=node.files.length;for(const child of node.directories)next.push(sized(child.digest));}
  levels.push(level.length);times.push(Math.round(performance.now()-began));directories+=level.length;level=next;
 }
 console.log(JSON.stringify({action:row.action.hash.slice(0,12),directories,files,depth:levels.length,perLevel:levels,msPerLevel:times,ms:times.reduce((a,b)=>a+b,0)}));
}
process.exit(0);
