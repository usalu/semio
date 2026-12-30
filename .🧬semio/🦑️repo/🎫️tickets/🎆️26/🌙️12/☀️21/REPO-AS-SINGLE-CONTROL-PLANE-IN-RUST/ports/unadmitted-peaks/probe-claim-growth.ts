import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

/** 🔬️ Probe: what the ledger of a sandbox says after a real child grew past its claim and the warden asked for the growth. Run from the checkout root: `bun <this file>`. */
const root=process.cwd(),capacity=join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const {admitUnadmittedTreeV1,wardenProcessStartV1}=await import(join(capacity,"🛡️warden/🔁️loop/🟦️.ts"));
const {claimGrowthWardenV1,HOST_WARDEN_POLICY_V1}=await import(join(capacity,"🛡️warden/🟦️.ts"));
const {readHostCapacityPolicyV1}=await import(join(capacity,"📏️decision/🟦️.ts"));
const decision=(await import(join(capacity,"🧪️tests/🧫️fixtures/🔣️.json"))).default;
const policy=readHostCapacityPolicyV1(decision.policy);
for(const [claim,grow] of [[256,300],[256,800]] as const){
 const directory=mkdtempSync(join(tmpdir(),"claim-growth-"));
 const child=Bun.spawn([process.execPath,"--eval",`await Bun.stdin.stream().getReader().read();const held=Buffer.alloc(${grow}*1048576,1);console.log(Math.floor(process.memoryUsage().rss/1048576));await Bun.sleep(20000);held.length;`],{stdin:"pipe",stdout:"pipe",stderr:"inherit"});
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),options={hostPolicy:policy,directory,sample:async()=>({host:{...decision.cases[0].host,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null}),sleep:(milliseconds:number)=>Bun.sleep(milliseconds)};
  const ledger=()=>readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")).reservedMegabytes);
  const first=await admitUnadmittedTreeV1({pid,start,kind:"test",megabytes:claim,label:"probe"},options),before=ledger();
  child.stdin.write("grow\n");child.stdin.flush();
  const megabytes=Number(new TextDecoder().decode((await child.stdout.getReader().read()).value));
  const wanted=claimGrowthWardenV1(HOST_WARDEN_POLICY_V1,[{pid,parent:1,group:pid,memoryKilobytes:megabytes*1024,stopped:false,elapsedSeconds:1,start,command:"probe"}],[{id:`${pid}.${start}`,pid,kind:"test",rank:1,elapsedSeconds:1,megabytes,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:true,start,grantMegabytes:before[0]}]);
  const answer=wanted.length===0?"not asked":await admitUnadmittedTreeV1({pid,start,kind:"test",megabytes:wanted[0].megabytes,label:"probe"},options);
  console.log(JSON.stringify({claim,first,treeMegabytes:megabytes,asked:wanted[0]?.megabytes,answer,before,after:ledger()}));
 }finally{child.kill();await child.exited;rmSync(directory,{recursive:true,force:true});}
}
process.exit(0);
