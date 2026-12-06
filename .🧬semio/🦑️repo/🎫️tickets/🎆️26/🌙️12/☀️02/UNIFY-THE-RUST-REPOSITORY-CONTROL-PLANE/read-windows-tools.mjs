/** 🔎️ Read the enrolled Windows tools result and timing from its published readiness origin. */
import {closeSync, fstatSync, openSync, readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const framework="🧰️framework/🔨️modules";
const product="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const source=(directory,path)=>pathToFileURL(join(root,directory,path)).href;
const {readFleetMachineV1}=await import(source(product,"🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {storeGateV1}=await import(source(framework,"📁️filesystem/🔌️store-gate/🟦️.ts"));
const store=readFleetMachineV1(root)?.storeRoot;
if(!store)throw Error("Enrolled worker store required");
await storeGateV1.settle(store);
if(!storeGateV1.open(store))throw Error("Worker store unavailable");

const directory=join(store,"v1","origins","g1-m05");
const observations={};
function read(name,maximum){
 const descriptor=openSync(join(directory,name),"r");
 try{
  const facts=fstatSync(descriptor);
  if(!facts.isFile()||facts.size>maximum)throw Error("Bounded readiness result required");
  observations[name]={bytes:facts.size,modifiedMs:facts.mtimeMs};
  return readFileSync(descriptor,"utf8");
 }finally{closeSync(descriptor);}
}

const mirrorStage=process.argv[2]??"tools";
if(!["tools","dependencies","workspace"].includes(mirrorStage))throw Error("Expected a declared Windows provisioning stage");
const status=JSON.parse(read("ready.json",65536));
const timings=JSON.parse(read("ready-timings.json",1048576));
let mirror;
try{mirror=read(`ready-log-${mirrorStage}.txt`,131072);}
catch(error){if(error.code!=="ENOENT")throw error;mirror=null;}
let readyCode=null;
try{
 const code=JSON.parse(read("sidecar-code.json",65536));
 if(code.version!==1||code.origin!==status.origin)throw Error("Expected the enrolled origin's sidecar code record");
 readyCode=code.roles?.ready??null;
}catch(error){if(error.code!=="ENOENT")throw error;}
console.log(JSON.stringify({status,tools:timings.runs.filter(run=>run.stage==="tools").slice(-4),dependencies:timings.runs.filter(run=>run.stage==="dependencies").slice(-6),workspace:timings.runs.filter(run=>run.stage==="workspace").slice(-6),mirrorStage,mirror,readyCode,observations}));
