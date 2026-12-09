/** 🔒️ Contract: nothing inside the folder of an open ticket is removed by any automated actor (sweep, collection, trim, owner), whatever the volume, the size, the age or the cap; every decision is audited. The scenarios are a language-agnostic fixture.
 * @see ../../🟦️.ts
 * @see ../🧫️fixtures/🔒️open-ticket/🔣️.json */
import{expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{LOCAL_OUTPUT_POLICY_V1 as limits}from"../../../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts";
import fixture from"../🧫️fixtures/🔒️open-ticket/🔣️.json"with{type:"json"};
import{sweepTicketGeneratedV1}from"../../🟦️.ts";

const HOUR=3600000,NOW=Date.UTC(2026,10,27,12,0,0),volumes={calm:{freeBytes:200*2**30,totalBytes:475*2**30},short:{freeBytes:16*2**30,totalBytes:475*2**30},null:null};
const aggressive={...limits,pressureIdleMilliseconds:0,idleMilliseconds:0,bigIdleMilliseconds:0};

test("an open ticket loses nothing in any scenario of the fixture and every folder decision is audited",async()=>{
 for(const scenario of fixture.scenarios){
  const root=mkdtempSync(join(tmpdir(),"ticket-generated-open-")),base=join(root,".🧬semio",fixture.ticket),folder=join(base,"🗑️generated");
  try{
   mkdirSync(folder,{recursive:true});writeFileSync(join(base,"🎫️ticket.json"),JSON.stringify({status:"open"}));
   for(const file of fixture.files){
    const path=join(folder,file.path);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(file.bytes,7));
    const when=(NOW-file.ageHours*HOUR)/1000;utimesSync(path,when,when);
   }
   const old=(NOW-200*HOUR)/1000;utimesSync(folder,old,old);utimesSync(base,old,old);
   const rows:Record<string,unknown>[]=[];
   const found=await sweepTicketGeneratedV1(root,{now:()=>NOW,holders:async()=>[],audit:row=>{rows.push(row);},actor:scenario.actor as"sweep"|"collect",requested:scenario.requested,volume:()=>volumes[String(scenario.volume)as keyof typeof volumes],dryRun:scenario.dryRun,limits:aggressive});
   for(const path of fixture.expect.remaining)expect(existsSync(join(folder,path)),`${scenario.name}: ${path}`).toBe(true);
   expect(found.filter(row=>row.state==="removed"||row.state==="would-remove"),scenario.name).toHaveLength(fixture.expect.removedRows);
   expect(rows.filter(row=>row.outcome==="removed"||row.outcome==="would-remove"),scenario.name).toHaveLength(0);
   expect(rows.filter(row=>row.outcome==="refused"&&row.reason==="open-ticket"),scenario.name).toHaveLength(fixture.expect.refusedFolderRows);
   expect(readFileSync(join(base,"🎫️ticket.json"),"utf8")).toContain("open");
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
