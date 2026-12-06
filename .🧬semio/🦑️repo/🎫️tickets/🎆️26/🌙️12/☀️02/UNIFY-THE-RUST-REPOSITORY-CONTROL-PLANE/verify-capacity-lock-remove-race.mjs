/** 🧪️ Deterministic private witness for replacement immediately before recursive removal. */
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve(process.cwd()),base=resolve(import.meta.dirname,"🗑️generated"),gateRoot=mkdtempSync(join(base,"lock-race-"));
const moduleRoot=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const gate=await import(pathToFileURL(join(moduleRoot,"🎫️gate/🟦️.ts")).href),decision=await import(pathToFileURL(join(moduleRoot,"📏️decision/🟦️.ts")).href);
const fixture=JSON.parse(readFileSync(join(moduleRoot,"🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
try{
 const policy=decision.readHostCapacityPolicyV1(fixture.policy),now=Date.now();
 if(!gate.takeHostLockV1(gateRoot,now,policy,process.pid))throw Error("initial lock missing");
 const old=gate.captureHostGrantFenceV1(gateRoot,process.pid),successor=`${process.ppid}:${now}:abcdefghijklmnopqrstuv`,lock=join(gateRoot,"lock");
 let before;
 gate.releaseHostLockV1(gateRoot,process.pid,{remove:path=>{rmSync(path,{recursive:true,force:true});mkdirSync(path);writeFileSync(join(path,"owner"),successor);before=readFileSync(join(path,"owner"),"utf8");rmSync(path,{recursive:true,force:true});}});
 const missing=!readFileSafe(join(lock,"owner"));
 if(old.holds()||before!==successor||!missing)throw Error("witness did not reach successor removal");
 console.log(JSON.stringify({version:1,successorPublished:before===successor,successorRemoved:missing}));
}finally{rmSync(gateRoot,{recursive:true,force:true});}
function readFileSafe(path){try{return readFileSync(path,"utf8");}catch{return undefined;}}
