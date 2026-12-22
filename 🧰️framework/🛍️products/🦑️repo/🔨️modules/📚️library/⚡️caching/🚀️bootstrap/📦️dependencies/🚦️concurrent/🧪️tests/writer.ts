import {existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {acquireConcurrentLeaseV1,concurrentLeasePortsV1} from "../💾️storage/🟦️.ts";

const [directory,role]=process.argv.slice(2),abort=new AbortController();
if(!directory||!role)throw Error("Expected lease directory and role");
const file=(name:string)=>join(directory,name);
const cancellation=setInterval(()=>{if(existsSync(file("cancel")))abort.abort(new Error("cancelled"));},20);
const ports=concurrentLeasePortsV1(directory,undefined,abort.signal,async()=>{writeFileSync(file("checked"),"yes");return existsSync(file("ready"));},()=>{});
try{
 const lease=await acquireConcurrentLeaseV1("build","/w/process-ensure","exclusive",ports,20000);
 if(role==="owner"||role==="owner-fail"){
  if(!lease)throw Error("Owner did not acquire lease");
  try{writeFileSync(file("owned"),"yes");while(!existsSync(file("release")))await Bun.sleep(20);}finally{lease.release();}
  if(role==="owner-fail")throw Error("fixture build failed");
 }else if(role==="successor"){
  if(!lease)throw Error("Successor coalesced without readiness");
  lease.release();writeFileSync(file("acquired"),"yes");
 }else{
  if(lease){lease.release();throw Error("Follower acquired lease instead of coalescing");}
  writeFileSync(file("coalesced"),"yes");
 }
}catch(error){if(abort.signal.aborted){writeFileSync(file("cancelled"),"yes");process.exitCode=130;}else throw error;}finally{clearInterval(cancellation);}
