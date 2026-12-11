import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
const {preparePersistentPhysicalLockV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"));
const {nativeRepoActiveFrontendV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts"));
process.send?.({kind:"ready"});
process.on("message",message=>{
 if(message?.kind!=="admit")return;
 let result="refused";let gate;
 try{
  gate=preparePersistentPhysicalLockV1(join(message.root,"fence.gate"));
  if(!gate.tryLock()){result="busy";}
  else{
   gate.verify();
   if(message.request!==message.expected)throw Error("generation differs from controller authorization");
   const active=nativeRepoActiveFrontendV1(process.platform,message.root,message.expected);
   const bytes=readFileSync(active.path),digest=createHash("sha256").update(bytes).digest("hex");
   if(digest!==message.expected||active.generation!==message.generation)throw Error("generation bytes changed");
   result="admitted";
  }
 }catch{}finally{gate?.close();}
 process.send?.({kind:"result",result});
});
