/** 🔐️ Contract of the ownership of ticket output: only the close of a ticket (a closed one) and the owner of that very ticket (an open one) may clear its `🗑️generated` folder, the local output worker only reports it, a foreign agent is refused with a typed bilingual fault and an audit row, a ticket with a live writer (recorded by pid and start time) is never cleared by a collector and the sweep reports the writer; the actor table equals an independent Python model.
 * @see ../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{ownProcessIdentityV1}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{sweepTicketGeneratedV1}from"../m123.ts";
import{LOCAL_OUTPUT_POLICY_V1 as policy,LocalOutputFaultV1,decideLocalOutputActorV1,localOutputFaultOfRemovalV1,localOutputTicketOfPathV1,refuseForeignLocalOutputRemovalV1,ticketProcessesV1}from"../m170.ts";
import{liveTicketWritersV1,registerTicketWriterV1,ticketWriterFolderV1}from"../m169.ts";
import{cleanRemovePath}from"../m175.ts";

const oracle=fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H197/proof/s2/m171.py")),scratch:string[]=[],NOW=Date.UTC(2026,10,28,12,0,0),DAY=86400000;
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=(args:readonly string[]):string=>{const run=spawnSync("python3",["-I",oracle,...args],{encoding:"utf8",maxBuffer:2**26});expect(run.status,run.stderr).toBe(0);return run.stdout;};
const checkout=():string=>{const root=mkdtempSync(join(tmpdir(),"ticket-owner-"));scratch.push(root);return root;};
const ticketFolder=(root:string,slug:string):string=>{const folder=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22",slug);mkdirSync(join(folder,"🗑️generated"),{recursive:true});return folder;};
const ticketId="26/11/22/MINE";

test("the ticket of a path is year, month, day and slug without the emoji, and only paths inside a ticket have one",()=>{
 expect(localOutputTicketOfPathV1(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/MINE/🗑️generated")).toBe(ticketId);
 expect(localOutputTicketOfPathV1(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/MINE")).toBe(ticketId);
 expect(localOutputTicketOfPathV1(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11")).toBeUndefined();
 expect(localOutputTicketOfPathV1("src/a.ts")).toBeUndefined();
});

test("the actor table equals the Python model on 300 seeded rows and every refusal code occurs",()=>{
 const rows=JSON.parse(python(["gen","300","180"])) as{ticket:string;actor:string;writers:number[];expected:string|null}[],root=checkout(),seen=new Set<string|null>();
 rows.forEach((row,index)=>{
  const[year,month,day,slug]=row.ticket.split("/"),folder=join(root,`.🧬semio/🦑️repo/🎫️tickets/🎆️${year}/🌙️${month}/☀️${day}/${slug}/🗑️generated`);
  const fault=localOutputFaultOfRemovalV1(root,folder,row.actor,{writers:row.writers,at:()=>NOW});
  expect(fault?.code??null,`row ${index} ${row.actor}`).toBe(row.expected);seen.add(fault?.code??null);
  if(fault!==undefined){expect(fault).toBeInstanceOf(LocalOutputFaultV1);expect(fault.text.en).not.toBe(fault.text.de);expect(fault.message).toContain(fault.text.en);}
 });
 expect([...seen].map(value=>value??"allowed").sort()).toEqual(["allowed","foreign-actor","foreign-ticket","worker-plan-only","writers-live"]);
 expect(decideLocalOutputActorV1(policy.owner,undefined)).toEqual({allow:true,reason:"worker"});
 expect(decideLocalOutputActorV1(policy.owner,ticketId)).toEqual({allow:false,reason:"worker-plan-only"});
 expect(decideLocalOutputActorV1("ticket-close:"+ticketId,ticketId)).toEqual({allow:true,reason:"ticket-close"});
 expect(decideLocalOutputActorV1("owner:"+ticketId,ticketId)).toEqual({allow:true,reason:"owner"});
});

test("a foreign agent's cleanup of a ticket's generated folder is refused with the typed fault, the audit row and an untouched folder; the owner and the close of that ticket are not refused",()=>{
 const root=checkout(),folder=join(ticketFolder(root,"MINE"),"🗑️generated");writeFileSync(join(folder,"out.log"),"x");
 const fault=localOutputFaultOfRemovalV1(root,folder,"owner:26/11/22/OTHER",{at:()=>NOW});
 expect(fault?.code).toBe("foreign-ticket");expect(fault?.ticket).toBe(ticketId);expect(fault?.text.en).toContain("owner of ticket "+ticketId);expect(fault?.text.de).toContain("Eigentümer des Tickets "+ticketId);
 const rows=readFileSync(join(root,...policy.auditPath),"utf8").trim().split("\n").map(row=>JSON.parse(row));
 expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({actor:"owner:26/11/22/OTHER",outcome:"refused",reason:"foreign-ticket",at:"2026-11-28T12:00:00.000Z"});
 expect(localOutputFaultOfRemovalV1(root,folder,"ticket-close:"+ticketId)).toBeUndefined();expect(localOutputFaultOfRemovalV1(root,folder,"owner:"+ticketId,{writers:[4242]})).toBeUndefined();
 expect(refuseForeignLocalOutputRemovalV1(root,folder,"agent")).toContain("Abgelehnt");
 expect(existsSync(join(folder,"out.log"))).toBe(true);
});

test("a writer is recorded by pid and start time: this process is live, a reused pid and an exited process are not and their records vanish, a damaged record counts for nothing",()=>{
 const root=checkout(),folder=ticketFolder(root,"MINE"),own=ownProcessIdentityV1(),finished=spawnSync(process.execPath,["-e","0"]);
 const mine=registerTicketWriterV1(root,folder,"driver",{now:()=>NOW});
 registerTicketWriterV1(root,folder,"reused",{identity:{pid:own.pid,startMs:own.startMs+DAY}});
 registerTicketWriterV1(root,folder,"gone",{identity:{pid:finished.pid!,startMs:Date.now()-1000}});
 writeFileSync(join(ticketWriterFolderV1(root,folder),"bad.json"),"{");
 const live=liveTicketWritersV1(root,folder);
 expect(live.map(row=>row.purpose)).toEqual(["driver"]);expect(live[0]).toMatchObject({pid:own.pid,startMs:own.startMs,atMs:NOW});
 expect(liveTicketWritersV1(root,folder).length,"the dead records were removed").toBe(1);
 const injected=liveTicketWritersV1(root,folder,{dead:()=>true});expect(injected).toEqual([]);
 mine.release();expect(liveTicketWritersV1(root,folder)).toEqual([]);
 expect(liveTicketWritersV1(root,join(root,"no-ticket"))).toEqual([]);
});

test("a collector skips a ticket with a live writer and says so: repo clean keeps its folders, the sweep reports the pid and, with no writer, only a leftover; the worker never removes the folder, the close of that ticket may",async()=>{
 const root=checkout(),folder=ticketFolder(root,"MINE"),generated=join(folder,"🗑️generated"),old=new Date(NOW-30*DAY);
 writeFileSync(join(generated,"out.log"),"x");
 for(const path of[join(generated,"out.log"),generated,folder])utimesSync(path,old,old);
 const writer=registerTicketWriterV1(root,folder,"long-running driver");
 const probe=await ticketProcessesV1(folder);
 const kept=await sweepTicketGeneratedV1(root,{now:()=>NOW,language:"en",status:()=>"closed"});
 expect(kept.map(row=>row.state)).toEqual(["kept"]);
 if(probe!==null){expect(kept[0]!.reason).toBe("held");expect(kept[0]!.pids).toContain(process.pid);}
 expect(existsSync(join(generated,"out.log"))).toBe(true);
 expect(cleanRemovePath(root,join(folder,"notes.md"),false,[])).toBe(false);
 writer.release();
 if(probe!==null){
  const done=await sweepTicketGeneratedV1(root,{now:()=>NOW,language:"en",status:()=>"closed",holders:async()=>[]});
  expect(done.map(row=>row.state)).toEqual(["leftover"]);expect(existsSync(generated)).toBe(true);
 }
 expect(localOutputFaultOfRemovalV1(root,generated,policy.owner,{at:()=>NOW})?.code).toBe("worker-plan-only");
 expect(localOutputFaultOfRemovalV1(root,generated,"ticket-close:"+ticketId)).toBeUndefined();
});
