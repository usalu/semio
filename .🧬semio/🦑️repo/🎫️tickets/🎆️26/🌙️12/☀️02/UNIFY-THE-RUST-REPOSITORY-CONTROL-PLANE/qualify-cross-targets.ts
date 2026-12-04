/** 🌐 Holds the registered source generation across both compiler processes and the Linux VM acceptance. */
import {spawn} from "node:child_process";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
const [workspace,id,subject,python]=process.argv.slice(2);
if(!workspace||!subject||!python||!/^[a-f0-9]{12}$/.test(id))throw Error("Workspace, checkout id, candidate and interpreter required");
const ticket=fileURLToPath(new URL(".",import.meta.url)),origin=resolve(workspace),state=join(origin,".cache"),cut=join(state,"s",id);
const owner=await import(pathToFileURL(join(origin,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const release=JSON.parse(await readFile(join(subject,"..","release-source.json"),"utf8"));
if(release.source.slice(0,12)!==id)throw Error("Candidate source mismatch");
for(let attempt=0;;attempt++){
 try{await readFile(join(cut,".snapshot.json"));break;}
 catch(error){if(error.code!=="ENOENT"||attempt>=240)throw error;await delay(1000);}
}
await owner.holdCheckoutSnapshotV1(origin,id,state);
if((await owner.requireCheckoutSnapshotRootV1(cut,origin)).digest!==release.source)throw Error("Held source mismatch");
console.log("Admitted",id,"holder",process.pid);
const run=(script,args,extra={})=>new Promise((resolve,reject)=>{
 const child=spawn(python,[join(ticket,script),...args],{cwd:origin,env:{...process.env,...extra},stdio:"inherit"});
 child.once("error",reject);child.once("close",(status,signal)=>status===0?resolve():reject(Error(script+" stopped "+(signal??status))));
});
const linux=async()=>{
 await run("qualify-linux-checkout.py",[cut,subject]);
 const receipt=join(ticket,"🗑️generated/routes",id+"-linux-subject.json"),binary=JSON.parse(await readFile(receipt,"utf8")).binary;
 await run("run-linux-guest.py",[binary],{SEMIO_GUEST_RELEASE_CHECKOUT:"1",SEMIO_GUEST_RELEASE_SUBJECT:receipt,SEMIO_GUEST_OCI:"1"});
};
const jobs=[linux()];
if(!process.argv.includes("--linux-only"))jobs.push(run("qualify-windows-checkout.py",[cut,subject]));
const results=await Promise.allSettled(jobs);
for(const r of results)if(r.status==="rejected")throw r.reason;
