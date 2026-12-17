import {readFile,readdir} from "node:fs/promises";
import {isIP} from "node:net";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {meshReachCauseV1} from "../🔁️replica/🧷️sidecars/🕸️mesh/🧭️reach/🟨️.mjs";
import meshSchema from "../🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};
import topology from "../🗺️topology/🔣️.json" with {type:"json"};

const originId=/^[a-z0-9][a-z0-9-]{0,39}$/u;
const time=value=>Number.isSafeInteger(value)&&value>0?value:null;
const word=value=>typeof value==="string"&&value.length<=80?value:null;
const interfaces=network=>(Array.isArray(network?.addresses)?network.addresses:[]).flatMap(row=>{
 const address=row?.address,family=typeof address==="string"?isIP(address):0;
 if(family===0)return [];
 const prefix=Number.isInteger(row.prefix)&&row.prefix>=0&&row.prefix<=(family===4?32:128)?row.prefix:null;
 return [{name:word(row.interface),address,family,prefix,scope:word(row.scope)}];
});

/** 🗺️ Projects declared group roles and observed local-store worker facts with their source timestamps. */
export function projectTopologyV1({machine,groups,observedAtMs,storeAvailable,partial=false,workers}){
 return {version:1,observedAtMs,observer:word(machine?.originId),group:word(machine?.groupId),storeAvailable,partial,
  groups:groups.map(({id,roles,ports,peers,server})=>({id,roles,ports,peerGroups:Object.keys(peers).sort(),storeProtocol:word(server?.protocol)})),
  workers:workers.map(({id,attest,ready,network,roster,reach})=>({
   id,platform:word(attest?.platform??ready?.platform??roster?.platform),
   addresses:[...new Set([...(Array.isArray(network?.addresses)?network.addresses.map(row=>row?.address):[]),
    ...(Array.isArray(roster?.addresses)?roster.addresses:[])].filter(address=>typeof address==="string"&&isIP(address)!==0))].sort(),
   interfaces:interfaces(network),
   addressObservedAtMs:time(network?.observedAtMs),sshPort:Number.isInteger(roster?.port)&&roster.port>0&&roster.port<=65535?roster.port:null,
   reach:word(reach),replicaAtMs:time(attest?.wallMs),replicaSync:typeof attest?.sync==="boolean"?attest.sync:null,
   workerState:word(ready?.state),workerStage:word(ready?.stage),workerAtMs:time(ready?.updatedMs)
  })).sort((left,right)=>left.id.localeCompare(right.id,"en"))};
}

/** 📡️ Reads the selected worker's existing replica store without probing peers or launching remote commands. */
export async function readTopologyV1(worktree,observedAtMs=Date.now(),{budgetMs=7000,readText=readFile}={}){
 const abort=new AbortController(),workers=new Map(),policy=meshSchema.definitions.Policy.const;
 let machine,storeAvailable=false,partial=false,probes;
 const json=async file=>{try{return JSON.parse(await readText(file,{encoding:"utf8",signal:abort.signal}));}catch{return undefined;}};
 const scan=async(directory,accept)=>{
  try{
   const entries=await readdir(directory,{withFileTypes:true});
   if(!abort.signal.aborted)accept(entries);
  }catch{}
 };
 const worker=id=>{
  if(!workers.has(id))workers.set(id,{id});
  return workers.get(id);
 };
 const pending=[];
 const collect=(row,key,file)=>pending.push(json(file).then(value=>{if(!abort.signal.aborted)row[key]=value;}));
 const load=async()=>{
  machine=await json(join(worktree,".cache","f","machine.json"));
  if(abort.signal.aborted||typeof machine?.storeRoot!=="string")return;
  const origins=join(machine.storeRoot,"v1","origins"),roster=join(machine.storeRoot,"v1","fleet","mesh","roster");
  await Promise.all([
   scan(origins,entries=>{
    storeAvailable=true;
    for(const entry of entries){
     if(!entry.isDirectory()||!originId.test(entry.name))continue;
     const row=worker(entry.name),directory=join(origins,entry.name);
     collect(row,"attest",join(directory,"attest.json"));
     collect(row,"ready",join(directory,"ready.json"));
     collect(row,"network",join(directory,"addresses.json"));
     collect(row,"parked",join(directory,"parked.json"));
    }
   }),
   scan(roster,entries=>{
    for(const entry of entries){
     const id=entry.name.slice(0,-5);
     if(!entry.name.endsWith(".json")||!originId.test(id))continue;
     pending.push(json(join(roster,entry.name)).then(value=>{
      if(!abort.signal.aborted&&value?.originId===id){
       storeAvailable=true;
       worker(id).roster=value;
      }
     }));
    }
   }),
   originId.test(machine.originId??"")?json(join(origins,machine.originId,"mesh.json")).then(value=>{probes=value?.probes;}):undefined
  ]);
  await Promise.all(pending);
 };
 let timer;
 try{
  await Promise.race([load(),new Promise(done=>{timer=setTimeout(()=>{partial=true;abort.abort();done();},budgetMs);})]);
 }finally{clearTimeout(timer);}
 const rows=[...workers.values()].map(row=>{
  if(row.id===machine?.originId||row.parked===undefined&&row.roster===undefined&&row.attest===undefined)return row;
  const stamp=time(row.attest?.wallMs);
  return {...row,reach:meshReachCauseV1({entry:row.roster,parked:row.parked!==undefined,
   attestAgeMs:stamp===null?null:Math.max(0,observedAtMs-stamp),probe:probes?.[row.id]},observedAtMs,policy)};
 });
 return projectTopologyV1({machine,groups:topology.groups,observedAtMs,storeAvailable,partial,workers:rows});
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 if(process.argv.length!==3){process.exitCode=2;}
 else{
  const snapshot=await readTopologyV1(resolve(process.argv[2]));
  process.stdout.write(`${JSON.stringify(snapshot)}\n`,()=>process.exit(0));
 }
}
