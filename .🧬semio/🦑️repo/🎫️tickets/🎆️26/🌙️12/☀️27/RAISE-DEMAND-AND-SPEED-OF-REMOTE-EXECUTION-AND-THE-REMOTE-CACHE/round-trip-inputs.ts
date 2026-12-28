// nice bun round-trip-inputs.ts <workspace root> [seconds] — collects the unit actions of the scheduler journal for a while, then reads their cached results (read only) and prints how each worker got the inputs.
import {join} from "node:path";
const root=process.argv[2]!,seconds=Number(process.argv[3]??90),library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),base=join(library,"🏗️build/🌐️remote-execution");
const {httpRemoteExecutionContentV1}=await import(join(base,"🗄️content/🟦️.ts"));
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(join(library,"🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts"));
const {decodeProtobufV1,REAPI_V1}=await import(join(base,"📡️wire/📦️protobuf/🟦️.ts"));
const {remoteExecutionPhasesOfMetadataV1}=await import(join(base,"🟦️.ts"));
const {remoteExecutionInputFetchOfV1}=await import(join(base,"👷️worker/🟦️.ts"));
const cache=resolveRemoteCacheV1(process.env,{root}),content=httpRemoteExecutionContentV1({endpoint:cache.contract.endpoint,token:cache.token,fetch:remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root})});
const seen=new Set<string>(),until=Date.now()+seconds*1000;
while(Date.now()<until){
 try{for(const row of JSON.parse(await Bun.file(join(root,".cache/f/sidecars/build-scheduler.operations.json")).text()).operations)if(row.platform.some((p:{name:string;value:string})=>p.name==="semio-offload-format"&&p.value==="argv-1"))seen.add(row.action.hash);}catch{}
 await Bun.sleep(2000);
}
let found=0;
console.log(`actions seen ${seen.size}`);
for(const hash of [...seen].slice(0,60)){
 const bytes=await content.readActionResult(cache.contract.instance,hash);if(!bytes)continue;
 const metadata=decodeProtobufV1(REAPI_V1.actionResult,bytes).execution_metadata,phases=remoteExecutionPhasesOfMetadataV1(metadata),tally=remoteExecutionInputFetchOfV1(metadata?.auxiliary_metadata);
 if(!phases||!tally)continue;found++;
 console.log(JSON.stringify({action:hash.slice(0,12),...phases,...tally}));
}
console.log(`results ${found}`);
process.exit(0);
