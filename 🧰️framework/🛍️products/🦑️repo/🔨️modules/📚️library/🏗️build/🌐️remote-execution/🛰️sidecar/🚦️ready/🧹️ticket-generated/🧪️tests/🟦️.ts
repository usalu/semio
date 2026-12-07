/** 🧹️ Contract: the local output worker clears a `🗑️generated` folder only when its ticket is closed, no live process works on it and it is idle for the limit that fits; an open ticket, a ticket without a readable manifest and a folder with a live process are kept whatever their age, every decision is audited and reported in both languages, a dry run removes nothing, and a deadline ends a sweep that takes too long (the replica never copies or deletes these folders).
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{closeSync,existsSync,ftruncateSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync,writeSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{compileIgnoreV1}from"../../../../../../../../🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
import{LOCAL_OUTPUT_POLICY_V1 as limits}from"../../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts";
import{TICKET_GENERATED_POLICY_V1 as policy,createTicketGeneratedSweepV1,sweepTicketGeneratedV1,ticketGeneratedEntriesV1,ticketGeneratedFoldersV1,ticketGeneratedPressureV1}from"../🟦️.ts";

const quiet={holders:async()=>[] as number[],audit:()=>{}};
const HOUR=3600000,NOW=Date.UTC(2026,10,27,12,0,0);
const ticket="🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22";
const build=():string=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-")),dirs=new Map<string,number>(),base=join(root,".🧬semio");
 const at=(path:string,hoursAgo:number,size:number=10)=>{
  const file=join(base,path);mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,Buffer.alloc(size,1));
  const when=(NOW-hoursAgo*HOUR)/1000;utimesSync(file,when,when);
  for(let dir=join(file,"..");dir.length>=base.length;dir=join(dir,"..")){dirs.set(dir,Math.max(dirs.get(dir)??0,when));}
 };
 at(`${ticket}/OLD/🗑️generated/target/a.o`,50,1000);at(`${ticket}/OLD/🗑️generated/target/b.o`,60,500);
 at(`${ticket}/BUSY/🗑️generated/target/a.o`,50);at(`${ticket}/BUSY/🗑️generated/deep/er/live.log`,0.2);
 at(`${ticket}/MID/🗑️generated/x`,5);
 at(`${ticket}/NOFE0F/🗑generated/x`,70);
 at(`${ticket}/OPEN/🗑️generated/target/a.o`,300);
 at(`${ticket}/KEEP/notes.md`,500);at(`${ticket}/KEEP/🧰️scripts/run.sh`,500);
 for(const name of["OLD","BUSY","MID","NOFE0F","KEEP"])writeFileSync(join(base,ticket,name,"🎫️ticket.json"),JSON.stringify({status:"closed"}));
 writeFileSync(join(base,ticket,"OPEN","🎫️ticket.json"),JSON.stringify({status:"open"}));
 for(const [dir,when] of dirs)utimesSync(dir,when,when);
 return root;
};
const oracle=(root:string,idleMs:number):string[]=>{
 const run=spawnSync("python3",["-I","-c","import os,sys,json\nbase=os.path.join(sys.argv[1],'.🧬semio','🦑️repo','🎫️tickets');limit=float(sys.argv[2]);out=[]\nfor y in sorted(os.listdir(base)):\n for m in sorted(os.listdir(os.path.join(base,y))):\n  for d in sorted(os.listdir(os.path.join(base,y,m))):\n   for t in sorted(os.listdir(os.path.join(base,y,m,d))):\n    for g in sorted(os.listdir(os.path.join(base,y,m,d,t))):\n     if 'generated' not in g or not os.path.isdir(os.path.join(base,y,m,d,t,g)):continue\n     try:closed=json.load(open(os.path.join(base,y,m,d,t,'🎫️ticket.json')))['status']=='closed'\n     except Exception:closed=False\n     if not closed:continue\n     p=os.path.join(base,y,m,d,t,g);newest=os.lstat(p).st_mtime\n     for r,ds,fs in os.walk(p):\n      for n in ds+fs:newest=max(newest,os.lstat(os.path.join(r,n)).st_mtime)\n     if newest*1000<limit:out.append(os.path.relpath(p,sys.argv[1]))\nprint(json.dumps(out))",root,String(NOW-idleMs)]);
 expect(run.status,run.stderr.toString()).toBe(0);
 return JSON.parse(run.stdout.toString());
};

test("the sweep removes exactly the folders that an independent walk finds idle, and nothing else",async()=>{
 const root=build();
 try{
  const expected=oracle(root,limits.idleMilliseconds).map(path=>path.normalize("NFC")).sort();
  expect(expected.length).toBe(2);
  const found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW}),removed=found.filter(row=>row.state==="removed").map(row=>row.path.normalize("NFC")).sort();
  expect(removed).toEqual(expected);
  expect(found.filter(row=>row.state==="kept"&&row.reason==="recent").map(row=>row.path.split("/")[6]).sort()).toEqual(["BUSY","MID"]);
  const open=found.find(row=>row.path.includes("/OPEN/"))!;
  expect([open.state,open.reason]).toEqual(["kept","open-ticket"]);
  expect(existsSync(join(root,".🧬semio",ticket,"OPEN/🗑️generated/target/a.o"))).toBe(true);
  const old=found.find(row=>row.path.includes("/OLD/"))!;
  expect([old.files,old.bytes,old.idleHours]).toEqual([2,1500,50]);
  for(const path of expected)expect(existsSync(join(root,path))).toBe(false);
  expect(existsSync(join(root,".🧬semio",ticket,"KEEP/notes.md"))).toBe(true);
  expect(existsSync(join(root,".🧬semio",ticket,"BUSY/🗑️generated/deep/er/live.log"))).toBe(true);
  expect(existsSync(join(root,".🧬semio",ticket,"MID/🗑️generated/x"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an open ticket within its cap loses nothing, not a big, long idle sparse folder on a short volume either, whatever holds or does not hold it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-open-")),base=join(root,".🧬semio",ticket);
 try{
  const make=(name:string,hoursAgo:number,size:number)=>{
   const folder=join(base,name,"🗑️generated"),file=join(folder,"image.bin");mkdirSync(folder,{recursive:true});
   const handle=openSync(file,"w");ftruncateSync(handle,size);closeSync(handle);
   const when=(NOW-hoursAgo*HOUR)/1000;utimesSync(file,when,when);utimesSync(folder,when,when);
   writeFileSync(join(base,name,"🎫️ticket.json"),JSON.stringify({status:"open"}));
   utimesSync(join(base,name),when,when);
  };
  make("BIG",48,2*2**30);make("SMALL",48,2**20);make("RECENT",2,2*2**30);
  const short={freeBytes:16*2**30,totalBytes:475*2**30},calm={freeBytes:200*2**30,totalBytes:475*2**30};
  const by=(rows:readonly{path:string;state:string;reason?:string}[])=>Object.fromEntries(rows.map(row=>[row.path.split("/")[6],[row.state,row.reason]]));
  const kept={BIG:["kept","open-ticket"],SMALL:["kept","open-ticket"],RECENT:["kept","open-ticket"]};
  for(const volume of[calm,short,null])for(const holders of[undefined,async()=>[4242],async()=>null])for(const requested of[false,true]){
   const rows=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>volume,requested,...holders===undefined?{}:{holders}});
   expect(by(rows),`${volume?.freeBytes} ${requested}`).toEqual(kept);
  }
  for(const name of["BIG","SMALL","RECENT"])expect(existsSync(join(base,name,"🗑️generated/image.bin"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a short volume shortens the idle limit, and a dry run reports without removing",async()=>{
 const root=build();
 try{
  const short={freeBytes:16*2**30,totalBytes:475*2**30};
  expect(ticketGeneratedPressureV1(short)).toBe(true);
  expect(ticketGeneratedPressureV1({freeBytes:200*2**30,totalBytes:475*2**30})).toBe(false);
  expect(ticketGeneratedPressureV1({freeBytes:null,totalBytes:null})).toBe(false);
  expect(ticketGeneratedPressureV1(null)).toBe(false);
  const lines:string[]=[],dry=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short,dryRun:true,report:line=>lines.push(line)});
  expect(dry.filter(row=>row.state==="would-remove").map(row=>row.path.split("/")[6]).sort()).toEqual(["MID","NOFE0F","OLD"]);
  expect(dry.filter(row=>row.state==="removed").length).toBe(0);
  expect(existsSync(join(root,".🧬semio",ticket,"MID/🗑️generated/x"))).toBe(true);
  expect(lines.length).toBe(3);expect(lines[0]).toContain(" / ");expect(lines[0]).toContain("16 GiB");
  const expected=oracle(root,limits.pressureIdleMilliseconds).length;
  expect(expected).toBe(3);
  const real=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short});
  expect(real.filter(row=>row.state==="removed").length).toBe(3);
  expect(existsSync(join(root,".🧬semio",ticket,"BUSY/🗑️generated/deep/er/live.log"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("links are never followed, a folder over the entry budget is kept as unknown, a failing removal never stops the next and the signal cancels",async()=>{
 const root=build(),outside=mkdtempSync(join(tmpdir(),"ticket-outside-"));
 try{
  writeFileSync(join(outside,"precious"),"x");utimesSync(join(outside,"precious"),1,1);
  mkdirSync(join(root,".🧬semio",ticket,"LINK"),{recursive:true});symlinkSync(outside,join(root,".🧬semio",ticket,"LINK/🗑️generated"));
  expect((await ticketGeneratedFoldersV1(root)).some(path=>path.includes("/LINK/"))).toBe(false);
  const small=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,entryBudget:1,dryRun:true});
  expect(small.filter(row=>row.state==="unknown").length).toBeGreaterThan(0);
  const failing=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,remove:async path=>{if(path.includes("/OLD/"))throw Error("busy");rmSync(path,{recursive:true,force:true});}});
  expect(failing.find(row=>row.path.includes("/NOFE0F/"))!.state).toBe("removed");
  expect(failing.find(row=>row.path.includes("/OLD/"))!.state).toBe("failed");
  await expect(sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,signal:AbortSignal.abort()})).rejects.toThrow();
  expect(existsSync(join(outside,"precious"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});}
});

test("the background sweep waits for its first delay, runs one at a time and every interval, and survives a failing sweep",async()=>{
 let clock=NOW,calls=0,fail=false;
 const sweep=createTicketGeneratedSweepV1({root:"/nowhere",now:()=>clock,sweep:async()=>{calls++;if(fail)throw Error("x");return[];}});
 expect(await sweep.tick()).toBe(false);
 clock+=policy.firstDelayMilliseconds;expect(await sweep.tick()).toBe(true);expect(calls).toBe(1);
 clock+=policy.intervalMilliseconds-1;expect(await sweep.tick()).toBe(false);
 clock+=1;fail=true;expect(await sweep.tick()).toBe(false);expect(calls).toBe(2);
 fail=false;clock+=policy.intervalMilliseconds;expect(await sweep.tick()).toBe(true);expect(calls).toBe(3);
});

test("the swept names are ignored by the root .gitignore, so the replica holds nothing of them and no other machine loses a file",()=>{
 const text=readFileSync(join(import.meta.dir,"../../../../../../../../../../../.gitignore"),"utf8"),ignore=compileIgnoreV1(text);
 for(const name of policy.names)expect(ignore.ignores(`.🧬semio/${ticket}/ANY/${name}`,true)).toBe(true);
 expect(ignore.ignores(`.🧬semio/${ticket}/ANY/notes.md`,false)).toBe(false);
});

test("an open ticket is never touched however old, a ticket without a readable manifest counts as open, and the pressure limit does not change that",async()=>{
 const root=build();
 try{
  const manifest=join(root,".🧬semio",ticket,"OLD/🎫️ticket.json");
  const short={freeBytes:2**30,totalBytes:475*2**30};
  rmSync(manifest);
  let found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short});
  expect(found.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"unknown-ticket"});
  writeFileSync(manifest,"{broken");
  found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short});
  expect(found.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"unknown-ticket"});
  writeFileSync(manifest,JSON.stringify({status:"open"}));
  found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short});
  expect(found.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"open-ticket"});
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a folder with a live process, or with processes that cannot be determined, is kept and the pids are named",async()=>{
 const root=build();
 try{
  const held=await sweepTicketGeneratedV1(root,{now:()=>NOW,audit:()=>{},holders:async()=>[4242]});
  expect(held.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"held",pids:[4242]});
  const unknown=await sweepTicketGeneratedV1(root,{now:()=>NOW,audit:()=>{},holders:async()=>null});
  expect(unknown.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"holders-unknown"});
  expect(unknown.filter(row=>row.state==="removed").length).toBe(0);
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a real process that names the ticket folder in its command line holds the folder",async()=>{
 if(process.platform==="win32")return;
 const root=build(),folder=join(root,".🧬semio",ticket,"OLD"),child=spawn("sh",["-c","sleep 30; true",folder],{stdio:"ignore"});
 try{
  await new Promise(done=>setTimeout(done,200));
  const lines:string[]=[];
  const found=await sweepTicketGeneratedV1(root,{now:()=>NOW,audit:()=>{},report:line=>lines.push(line)});
  expect(found.find(row=>row.path.includes("/OLD/"))).toMatchObject({state:"kept",reason:"held"});
  expect(found.find(row=>row.path.includes("/OLD/"))!.pids).toEqual([child.pid!]);
  expect(existsSync(join(folder,"🗑️generated/target/a.o"))).toBe(true);
 }finally{child.kill();rmSync(root,{recursive:true,force:true});}
});

test("every decision reaches the audit log in both languages, and a dry run says what it would do without doing it",async()=>{
 const root=build();
 try{
  const rows:{outcome:string;reason:string;path:string;text:{en:string;de:string};dryRun:boolean}[]=[];
  await sweepTicketGeneratedV1(root,{holders:async()=>[],now:()=>NOW,dryRun:true,audit:row=>rows.push(row)});
  expect(rows.filter(row=>row.outcome==="would-remove").length).toBe(2);
  expect(rows.filter(row=>row.outcome==="refused").map(row=>row.reason).sort()).toEqual(["open-ticket","recent","recent"]);
  for(const row of rows){expect(row.dryRun).toBe(true);expect(row.text.en.length).toBeGreaterThan(0);expect(row.text.de).not.toBe(row.text.en);}
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
  await sweepTicketGeneratedV1(root,{holders:async()=>[],now:()=>NOW});
  const file=join(root,...limits.auditPath),written=readFileSync(file,"utf8").trim().split("\n").map(line=>JSON.parse(line));
  expect(written.filter(row=>row.outcome==="removed").length).toBe(2);
  expect(written.every(row=>row.actor===limits.owner)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a sweep that runs past its deadline stops, keeps the rest as unknown and says so in both languages",async()=>{
 const root=build();
 try{
  let clock=NOW;const lines:string[]=[];
  const found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>{clock+=1000;return clock;},deadlineMilliseconds:2500,report:line=>lines.push(line)});
  expect(found.some(row=>row.state==="unknown")).toBe(true);
  expect(lines.some(line=>line.includes("deadline")&&line.includes("Frist"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a sweep that hangs is abandoned after twice its deadline, with a bilingual line, and the next tick sweeps afresh",async()=>{
 let clock=NOW,calls=0;const lines:string[]=[],signals:AbortSignal[]=[];
 const sweep=createTicketGeneratedSweepV1({root:"/nowhere",now:()=>clock,report:line=>lines.push(line),sweep:(_root,options)=>{calls++;signals.push(options!.signal!);return calls===1?new Promise<never>(()=>{}):Promise.resolve([]);}});
 clock+=policy.firstDelayMilliseconds;
 const hung=sweep.tick();
 clock+=policy.sweepDeadlineMilliseconds*2-1;expect(await sweep.tick()).toBe(false);expect(calls).toBe(1);expect(signals[0]!.aborted).toBe(false);
 clock+=1;expect(await sweep.tick()).toBe(true);
 expect(calls).toBe(2);expect(signals[0]!.aborted).toBe(true);
 expect(await hung).toBe(false);
 expect(lines).toHaveLength(1);expect(lines[0]).toContain("abandoned");expect(lines[0]).toContain("aufgegeben");
});

test("an aborted worker signal reaches the running sweep",async()=>{
 const outer=new AbortController();let seen:AbortSignal|undefined,clock=NOW;
 const sweep=createTicketGeneratedSweepV1({root:"/nowhere",now:()=>clock,signal:outer.signal,sweep:(_root,options)=>{seen=options!.signal;return new Promise<never>(()=>{});}});
 clock+=policy.firstDelayMilliseconds;
 const pending=sweep.tick();outer.abort(new Error("stop"));
 expect(await pending).toBe(false);expect(seen!.aborted).toBe(true);
});

test("a requested sweep applies the rules of a short volume at once to a closed ticket on a calm or an unmeasured volume and leaves the open ticket alone, and both languages say it was requested",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-requested-")),base=join(root,".🧬semio",ticket);
 try{
  const make=(name:string,status:string,hoursAgo:number,size:number)=>{
   const folder=join(base,name,"🗑️generated"),file=join(folder,"image.bin");mkdirSync(folder,{recursive:true});
   const handle=openSync(file,"w");ftruncateSync(handle,size);closeSync(handle);
   const when=(NOW-hoursAgo*HOUR)/1000;utimesSync(file,when,when);utimesSync(folder,when,when);
   writeFileSync(join(base,name,"🎫️ticket.json"),JSON.stringify({status}));utimesSync(join(base,name),when,when);
  };
  make("BIG","closed",2,2*2**30);make("OPEN","open",48,2*2**30);make("SMALL","closed",0,2**20);
  const short={freeBytes:16*2**30,totalBytes:475*2**30},calm={freeBytes:200*2**30,totalBytes:475*2**30};
  const shape=(rows:readonly{path:string;state:string;reason?:string;bytes:number}[])=>rows.map(row=>[row.path.split("/")[6],row.state,row.reason]);
  const lines:string[]=[],asked=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>calm,requested:true,dryRun:true,report:line=>lines.push(line)});
  expect(shape(asked)).toEqual(shape(await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short,dryRun:true})));
  expect(shape(asked)).toEqual([["BIG","would-remove","pressure"],["OPEN","kept","open-ticket"],["SMALL","kept","recent"]]);
  expect(shape(await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>null,requested:true,dryRun:true}))).toEqual(shape(asked));
  expect(lines).toHaveLength(1);expect(lines[0]).toContain("a collection was requested");expect(lines[0]).toContain("eine Bereinigung wurde angefordert");
  const real=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>calm,requested:true});
  expect(real.find(row=>row.path.includes("BIG"))?.state).toBe("removed");expect(existsSync(join(base,"BIG/🗑️generated"))).toBe(false);
  expect(existsSync(join(base,"OPEN/🗑️generated/image.bin"))).toBe(true);expect(existsSync(join(base,"SMALL/🗑️generated/image.bin"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

const names=(rows:readonly{path:string;state:string;reason?:string}[])=>Object.fromEntries(rows.filter(row=>row.path.includes("/🗑")).map(row=>[row.path.split("/")[6],[row.state,row.reason]]));

test("the ownership guard keeps a folder with tracked files, with an unknown tracked answer or with a live writer, in a dry run too, and says why in both languages",async()=>{
 const root=build(),rows:{outcome:string;reason:string;text:{en:string;de:string}}[]=[];
 try{
  const audit=(row:{outcome:string;reason:string;text:{en:string;de:string}})=>{rows.push(row);};
  const tracked=async(_root:string,folder:string)=>folder.includes("/OLD/")?["x/🗑️generated/target/a.o"]:[] as string[];
  const found=await sweepTicketGeneratedV1(root,{...quiet,audit,now:()=>NOW,tracked});
  expect(names(found)).toMatchObject({OLD:["kept","tracked"],NOFE0F:["removed","age"]});
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
  const refusal=rows.find(row=>row.reason==="not-allowed")!;
  expect(refusal.outcome).toBe("refused");expect(refusal.text.en).toContain("version control tracks");expect(refusal.text.de).toContain("Versionsverwaltung");
  const unknown=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,tracked:async()=>null,dryRun:true});
  expect(names(unknown)).toMatchObject({OLD:["kept","tracked-unknown"]});
  expect(unknown.filter(row=>row.state==="would-remove").length).toBe(0);
  const writers=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,tracked:async()=>[],writers:(_root,ticketFolder)=>ticketFolder.endsWith("/OLD")?[4711]:[]});
  expect(names(writers)).toMatchObject({OLD:["kept","writers-live"]});
  expect(writers.find(row=>row.path.includes("/OLD/"))!.pids).toEqual([4711]);
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a requested collection of a closed ticket under a short volume still never removes what git tracks, and an open ticket keeps its folder",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-collect-")),base=join(root,".🧬semio",ticket);
 try{
  const make=(name:string,status:string)=>{
   const folder=join(base,name,"🗑️generated"),file=join(folder,"image.bin");mkdirSync(folder,{recursive:true});
   const handle=openSync(file,"w");ftruncateSync(handle,2*2**30);closeSync(handle);
   const when=(NOW-48*HOUR)/1000;utimesSync(file,when,when);utimesSync(folder,when,when);writeFileSync(join(base,name,"🎫️ticket.json"),JSON.stringify({status}));utimesSync(join(base,name),when,when);
   return{folder,file};
  };
  const closed=make("BIG","closed"),open=make("OPEN","open"),short={freeBytes:16*2**30,totalBytes:475*2**30};
  const kept=await sweepTicketGeneratedV1(root,{...quiet,actor:"collect",now:()=>NOW,volume:()=>short,tracked:async()=>[".🧬semio/x/🗑️generated/image.bin"]});
  expect(names(kept)).toEqual({BIG:["kept","tracked"],OPEN:["kept","open-ticket"]});expect(existsSync(closed.file)).toBe(true);
  const gone=await sweepTicketGeneratedV1(root,{...quiet,actor:"collect",now:()=>NOW,volume:()=>short,tracked:async()=>[]});
  expect(names(gone)).toEqual({BIG:["removed","pressure"],OPEN:["kept","open-ticket"]});expect(existsSync(closed.folder)).toBe(false);expect(existsSync(open.file)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("with a real git repository the sweep keeps a folder that holds an index entry and removes the idle one beside it",async()=>{
 const root=build();
 try{
  expect(spawnSync("git",["init","-q"],{cwd:root}).status).toBe(0);
  expect(spawnSync("git",["add","-f","--",`.🧬semio/${ticket}/OLD/🗑️generated/target/a.o`],{cwd:root}).status).toBe(0);
  const found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW});
  expect(names(found)).toMatchObject({OLD:["kept","tracked"],NOFE0F:["removed","age"]});
  expect(existsSync(join(root,".🧬semio",ticket,"OLD/🗑️generated/target/a.o"))).toBe(true);
  expect(existsSync(join(root,".🧬semio",ticket,"NOFE0F/🗑generated/x"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

const KIB=1024,CAP=700*KIB,capped={...limits,openCapBytes:CAP};
const lanes=(name:string,status:string="open",extraHours:number=0):{root:string;base:string;folder:string;entry:(lane:string)=>string}=>{
 const root=mkdtempSync(join(tmpdir(),"ticket-generated-trim-")),base=join(root,".🧬semio",ticket,name),folder=join(base,"🗑️generated");
 mkdirSync(folder,{recursive:true});writeFileSync(join(base,"🎫️ticket.json"),JSON.stringify({status}));
 const put=(lane:string,hoursAgo:number,size:number,file:string="out.bin")=>{
  const path=lane.includes(".")?join(folder,lane):join(folder,lane,"deep",file);mkdirSync(join(path,".."),{recursive:true});
  const handle=openSync(path,"w");writeSync(handle,Buffer.alloc(size,7));closeSync(handle);
  const when=(NOW-hoursAgo*HOUR)/1000;utimesSync(path,when,when);
  for(let dir=join(path,"..");dir.length>folder.length;dir=join(dir,".."))utimesSync(dir,when,when);
 };
 put("note.log",100+extraHours,10);put("L1",48+extraHours,300*KIB);put("L2",30+extraHours,300*KIB);put("L3",12+extraHours,300*KIB);put("L4",1+extraHours,300*KIB);
 const old=(NOW-(100+extraHours)*HOUR)/1000;utimesSync(folder,old,old);utimesSync(base,old,old);
 return{root,base,folder,entry:lane=>join(folder,lane)};
};
const trimOracle=(folder:string,nowSeconds:number,idleSeconds:number,capBytes:number):string[]=>{
 const run=spawnSync("python3",["-I","-c","import os,sys,json\nfolder,now,idle,cap=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),int(sys.argv[4])\nrows=[]\nfor name in os.listdir(folder):\n p=os.path.join(folder,name);newest=os.lstat(p).st_mtime;total=0\n for r,ds,fs in os.walk(p):\n  newest=max([newest,os.lstat(r).st_mtime]+[os.lstat(os.path.join(r,f)).st_mtime for f in fs])\n  for f in fs:total+=os.lstat(os.path.join(r,f)).st_blocks*512\n if not os.path.isdir(p):total=os.lstat(p).st_blocks*512\n rows.append((newest,name,total))\nrows.sort()\nsum_=sum(r[2] for r in rows);out=[]\nfor newest,name,total in rows:\n if sum_<=cap:break\n if now-newest>=idle:\n  out.append(name);sum_-=total\nprint(json.dumps(out))",folder,String(nowSeconds),String(idleSeconds),String(capBytes)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const rowsOf=(rows:readonly{path:string;state:string;reason?:string}[])=>rows.filter(row=>row.path.includes("/🗑️generated/")).map(row=>[row.path.split("/🗑️generated/")[1],row.state,row.reason]);

test("an open ticket over its cap loses exactly the idle entries an independent walk picks, the longest rested first, and stops once it is within the cap",async()=>{
 const{root,folder,entry}=lanes("OPEN");
 try{
  const expected=trimOracle(folder,NOW/1000,limits.openEntryIdleMilliseconds/1000,CAP);
  expect(expected).toEqual(["note.log","L1","L2"]);
  const lines:string[]=[],found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,limits:capped,report:line=>lines.push(line)});
  expect(rowsOf(found)).toEqual(expected.map(name=>[name,"removed","trim"]));
  for(const name of expected)expect(existsSync(entry(name))).toBe(false);
  for(const name of["L3","L4"])expect(existsSync(entry(name))).toBe(true);
  expect(existsSync(folder)).toBe(true);
  expect(found.find(row=>row.path.endsWith("/L1"))).toMatchObject({files:1,bytes:300*KIB,idleHours:48});
  expect(found.find(row=>row.path.endsWith("/🗑️generated")&&row.reason==="open-ticket")).toBeDefined();
  expect(lines).toHaveLength(3);expect(lines[1]).toContain("over its 700 KiB cap");expect(lines[1]).toContain("liegt über seiner Grenze");
  const again=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,limits:capped});
  expect(rowsOf(again)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a trim never touches an entry something holds, one whose holders are unknown, one with a tracked file or a live writer, and a dry run removes nothing",async()=>{
 const made:string[]=[],fresh=()=>{const lane=lanes("OPEN");made.push(lane.root);return lane;};
 try{
  const a=fresh(),held=await sweepTicketGeneratedV1(a.root,{...quiet,now:()=>NOW,limits:capped,holders:async(_ticket,path)=>path===a.entry("L1")?[4242]:[]});
  expect(rowsOf(held)).toEqual([["note.log","removed","trim"],["L1","kept","held"],["L2","removed","trim"],["L3","removed","trim"]]);
  expect(held.find(row=>row.path.endsWith("/L1"))!.pids).toEqual([4242]);
  expect(existsSync(a.entry("L1"))).toBe(true);expect(existsSync(a.entry("L4"))).toBe(true);
  const b=fresh(),unknown=await sweepTicketGeneratedV1(b.root,{...quiet,now:()=>NOW,limits:capped,holders:async()=>null});
  expect(rowsOf(unknown)).toEqual(["note.log","L1","L2","L3"].map(name=>[name,"kept","holders-unknown"]));
  for(const name of["note.log","L1","L2","L3","L4"])expect(existsSync(b.entry(name))).toBe(true);
  const c=fresh(),tracked=await sweepTicketGeneratedV1(c.root,{...quiet,now:()=>NOW,limits:capped,tracked:async(_root,path)=>path===c.entry("L1")?["x"]:[]});
  expect(rowsOf(tracked)).toEqual([["note.log","removed","trim"],["L1","kept","tracked"],["L2","removed","trim"],["L3","removed","trim"]]);
  expect(existsSync(c.entry("L1"))).toBe(true);
  const d=fresh(),writers=await sweepTicketGeneratedV1(d.root,{...quiet,now:()=>NOW,limits:capped,tracked:async()=>[],writers:()=>[31]});
  expect(rowsOf(writers)).toEqual(["note.log","L1","L2","L3"].map(name=>[name,"kept","writers-live"]));
  for(const name of["note.log","L1","L2","L3","L4"])expect(existsSync(d.entry(name))).toBe(true);
  const e=fresh(),lines:string[]=[],dry=await sweepTicketGeneratedV1(e.root,{...quiet,now:()=>NOW,limits:capped,tracked:async()=>[],writers:()=>[],dryRun:true,report:line=>lines.push(line)});
  expect(rowsOf(dry)).toEqual([["note.log","would-remove","trim"],["L1","would-remove","trim"],["L2","would-remove","trim"]]);expect(lines[0]).toContain("Würde");
  for(const name of["note.log","L1","L2","L3","L4"])expect(existsSync(e.entry(name))).toBe(true);
 }finally{for(const root of made)rmSync(root,{recursive:true,force:true});}
});

test("a short volume trims entries by the pressure limit, a calm one keeps the rested-too-little ones, and a closed ticket's folder is still removed whole",async()=>{
 const{root,entry}=lanes("OPEN"),short={freeBytes:16*2**30,totalBytes:475*2**30},calm={freeBytes:200*2**30,totalBytes:475*2**30};
 try{
  const calmRows=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,limits:{...capped,openCapBytes:CAP/2},volume:()=>calm});
  expect(rowsOf(calmRows).map(row=>row[0])).toEqual(["note.log","L1","L2","L3"]);
  expect(existsSync(entry("L4"))).toBe(true);
  const shortRows=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,limits:{...capped,openCapBytes:CAP/4},volume:()=>short});
  expect(rowsOf(shortRows)).toEqual([["L4","removed","trim"]]);
 }finally{rmSync(root,{recursive:true,force:true});}
 const closed=lanes("CLOSED","closed",100);
 try{
  const rows=await sweepTicketGeneratedV1(closed.root,{...quiet,now:()=>NOW,limits:capped});
  expect(rows.map(row=>[row.state,row.reason])).toEqual([["removed","age"]]);expect(existsSync(closed.folder)).toBe(false);
 }finally{rmSync(closed.root,{recursive:true,force:true});}
});

test("a real process that names an entry of an open ticket's folder holds that entry and nothing else",async()=>{
 if(process.platform==="win32")return;
 const{root,entry}=lanes("OPEN"),child=spawn("sh",["-c","sleep 30; true",entry("L1")],{stdio:"ignore"});
 try{
  await new Promise(done=>setTimeout(done,200));
  const found=await sweepTicketGeneratedV1(root,{now:()=>NOW,audit:()=>{},limits:capped});
  expect(rowsOf(found)).toEqual([["note.log","removed","trim"],["L1","kept","held"],["L2","removed","trim"],["L3","removed","trim"]]);
  expect(found.find(row=>row.path.endsWith("/L1"))!.pids).toContain(child.pid!);
  expect(existsSync(entry("L1"))).toBe(true);
 }finally{child.kill();rmSync(root,{recursive:true,force:true});}
});

test("the entry measure counts physical bytes like an independent block walk, never follows a link, counts a sparse image by what it holds, and is no basis once the budget ends",async()=>{
 const{root,folder}=lanes("OPEN");
 try{
  const handle=openSync(join(folder,"sparse.img"),"w");ftruncateSync(handle,3*2**30);closeSync(handle);
  symlinkSync(root,join(folder,"link"));
  const measured=await ticketGeneratedEntriesV1(folder,{budget:1000}),by=Object.fromEntries(measured.entries.map(row=>[row.name,row]));
  expect(measured.complete).toBe(true);
  expect(by["L1"]).toMatchObject({files:1,bytes:300*KIB});
  expect(by["sparse.img"]!.bytes).toBeLessThan(2**20);
  expect(by["link"]!.files).toBe(1);expect(by["link"]!.bytes).toBeLessThan(2**14);
  if(process.platform!=="win32"){
   const run=spawnSync("python3",["-I","-c","import os,sys,json\nf=sys.argv[1];print(json.dumps({n:sum(os.lstat(os.path.join(r,x)).st_blocks*512 for r,_,fs in os.walk(os.path.join(f,n)) for x in fs) for n in ['L1','L2','L3','L4']}))",folder],{encoding:"utf8"});
   expect(run.status,run.stderr).toBe(0);
   const walked=JSON.parse(run.stdout) as Record<string,number>;
   for(const[name,bytes]of Object.entries(walked))expect(by[name]!.bytes,name).toBe(bytes);
  }
  expect((await ticketGeneratedEntriesV1(folder,{budget:2})).complete).toBe(false);
  const controller=new AbortController();controller.abort();
  expect((await ticketGeneratedEntriesV1(folder,{budget:1000,signal:controller.signal})).complete).toBe(false);
  const found=await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,limits:capped,entryBudget:2});
  expect(found.map(row=>row.state)).toEqual(["unknown"]);expect(existsSync(join(folder,"L1"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
