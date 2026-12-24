import {mkdirSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import * as protocol from "../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts";
import {HOSTS_POLICY_V1,hostsTextV1,validateHostRecordV1} from "../🟦️.ts";
import {collectHostRecordV1,systemHostProbePortsV1,HOST_RECORD_FILE_V1,type HostProbeStateV1} from "../📟️probe/🟦️.ts";

/** 🛰️ The `fleet-host` sidecar of the replica daemon: every `record.intervalMilliseconds` it reads the host sample of this machine (cores, load, CPU, memory, swap, disk, power, thermal) and publishes it atomically as `<store>/v1/origins/<origin>/host.json` and as a local copy in the replica cache; the coordinator view `repo fleet hosts` reads those records. It runs on every member and server and keeps running when the machine is retired, because a retired worker still serves offloaded work.
 * @see ../🧬️schema/🔣️.json */
const {SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:self,SEMIO_FLEET_ROOT:worktree,SEMIO_FLEET_SIDECAR_RECORD:record,SEMIO_FLEET_SIDECAR_LEASE:base,SEMIO_FLEET_SIDECAR_LEASE_MS:declared}=process.env;
if(!store||!self||!worktree||!record||!base||!/^g[0-9]+-(server|m[0-9]+)$/u.test(self))throw Error("fleet context missing");
const abort=new AbortController(),stop=()=>abort.abort();
for(const name of ["SIGTERM","SIGINT"] as const)process.once(name,stop);
const startedMs=Date.now(),entrySha256=protocol.sidecarEntryHashV1(fileURLToPath(import.meta.url));
if(!entrySha256)throw Error("host sampler entry unreadable");
const lease=protocol.sidecarLeaseOfV1(base,process.pid),expire=Number(declared)||protocol.sidecarProtocolV1.leaseMilliseconds;
const tick=()=>{
 const other=protocol.readSidecarRecordV1(record);
 if(other&&other.pid!==process.pid&&protocol.sidecarRecordLivesV1(other)&&Date.now()-other.wallMs<15000)return stop();
 if(protocol.sidecarLeaseExpiredV1(lease,Date.now(),expire,startedMs))return stop();
 protocol.writeSidecarRecordV1(record,{version:1,name:"fleet-host",...ownProcessIdentityV1(),startedMs,wallMs:Date.now(),entrySha256});
};
tick();
const heartbeat=setInterval(tick,2000);
const publish=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,text,{mode:0o644});renameSync(temporary,file);};
const meshFailed=(error:unknown):void=>console.error("agent mesh",error instanceof Error?error.message:String(error));
const mesh=import("../../../../../📮️agent-mesh/🛰️service/🟦️.ts").then(service=>service.runAgentMeshServiceV1(service.agentMeshPortsV1(worktree,store,self),abort.signal,meshFailed)).catch(meshFailed);
const ports=systemHostProbePortsV1(self,worktree),state:HostProbeStateV1={cpu:null,rapl:null,atMs:null,swappedOutMegabytes:null};
try{
 while(!abort.signal.aborted){
  const began=Date.now();
  try{
   const sample=await collectHostRecordV1(ports,state),problems=validateHostRecordV1(sample);
   if(problems.length>0)throw Error(problems.slice(0,3).join("; "));
   const text=JSON.stringify(sample)+"\n";
   if(text.length>HOSTS_POLICY_V1.record.maximumBytes)throw Error("record too large");
   publish(join(worktree,".cache","f",HOST_RECORD_FILE_V1),text);
   if(await storeGateV1.settle(store)==="ok")publish(join(store,"v1","origins",self,HOST_RECORD_FILE_V1),text);
  }catch(error){
   if(!abort.signal.aborted)console.error(hostsTextV1("en","sidecar.failed")+" / "+hostsTextV1("de","sidecar.failed"),error instanceof Error?error.message:String(error));
  }
  await delay(Math.max(1000,HOSTS_POLICY_V1.record.intervalMilliseconds-(Date.now()-began)),undefined,{signal:abort.signal}).catch(()=>{});
 }
}finally{clearInterval(heartbeat);await mesh;}
