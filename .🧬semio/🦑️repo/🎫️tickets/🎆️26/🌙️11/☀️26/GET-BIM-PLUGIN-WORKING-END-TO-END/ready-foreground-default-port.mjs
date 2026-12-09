import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import assert from "node:assert/strict";

const ready=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts")).href);
const identity=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts")).href);
const base=mkdtempSync(fileURLToPath(new URL("./🗑️generated/default-queue-",import.meta.url))),root=join(base,"root"),capacity=join(base,"host-capacity"),readyQueue=join(root,".cache","f","ready","queue"),capacityQueue=join(capacity,"queue");
try{
 mkdirSync(readyQueue,{recursive:true});mkdirSync(capacityQueue,{recursive:true});
 const now=Date.now(),start=identity.readProcessStartV1(process.pid,process.platform);assert.equal(typeof start,"number");
 const row={arrivedAtMs:now-400000,pid:process.pid,startMs:start,request:{id:"fixture-queue-123",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:3072,cpuPerJob:1}};
 const ports=await ready.createReadyPortsV1({root,home:base,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:capacity},origin:"fixture",group:undefined,say:()=>{}});
 writeFileSync(join(capacityQueue,"live.json"),JSON.stringify(row));assert.equal(ports.foregroundBusy(),true,"the actual host-capacity queue must be read");
 rmSync(join(capacityQueue,"live.json"));writeFileSync(join(readyQueue,"decoy.json"),JSON.stringify(row));assert.equal(ports.foregroundBusy(),false,"the readiness queue decoy must not be read");
 writeFileSync(join(capacityQueue,"dead.json"),JSON.stringify({...row,pid:99999999}));writeFileSync(join(capacityQueue,"bad.json"),"{");assert.equal(ports.foregroundBusy(),false,"dead or malformed waiters must not defer");
 console.log("default readiness foreground port follows the host-capacity queue and ignores decoys and dead rows");
}finally{rmSync(base,{recursive:true,force:true});}
