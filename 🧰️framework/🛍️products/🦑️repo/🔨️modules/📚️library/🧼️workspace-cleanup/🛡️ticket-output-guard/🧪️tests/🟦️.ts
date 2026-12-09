/** 🛡️ Contract: the `🗑️generated` folder of a ticket belongs to that ticket: the ownership table (language-agnostic fixture, checked against an independent Python oracle) decides who may clear it, files that git tracks and live registered writers stop every removal, and the table agrees with the local output policy on the status rules.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{decideLocalOutputRemovalV1}from"../../🏠️local-outputs/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import{TICKET_OUTPUT_GUARD_POLICY_V1 as policy,decideTicketOutputOwnershipV1,gitTrackedBelowV1,guardTicketOutputV1,liveTicketWritersV1,registerTicketWriterV1,ticketOutputVerdictTextV1,ticketWriterFolderV1,type TicketOutputStatusV1}from"../🟦️.ts";

const scratch=(name:string):string=>mkdtempSync(join(tmpdir(),`guard-${name}-`));
const git=(cwd:string,...args:string[])=>{const run=spawnSync("git",args,{cwd,encoding:"utf8"});expect(run.status,run.stderr).toBe(0);};

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
 expect(fixture.cases.length).toBe((policy.owners.length+1)*3*3*3);
});

test("every ownership vector holds",()=>{
 for(const row of fixture.cases)expect(decideTicketOutputOwnershipV1({actor:row.actor,status:row.status as TicketOutputStatusV1,tracked:row.tracked,writers:row.writers}),JSON.stringify(row)).toEqual({allow:row.allow,reason:row.reason as never});
});

test("no actor of the table may clear any file of an open ticket, with nothing tracked and no writer alive",()=>{
 for(const owner of policy.owners){
  expect(owner.open,owner.actor).toBe("refuse");
  expect(decideTicketOutputOwnershipV1({actor:owner.actor,status:"open",tracked:[],writers:[]}),owner.actor).toEqual({allow:false,reason:"not-owner"});
 }
 expect(policy.owners.map(owner=>owner.actor)).not.toContain("trim");
});

test("the independent Python oracle reaches the same verdicts and the same writer keys",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("the sweep and the collection agree with the local output policy on every status and pressure, the close and the purge never touch an open ticket",()=>{
 for(const status of["open","closed","unknown"]as const)for(const pressure of[false,true]){
  const policyAllows=decideLocalOutputRemovalV1({status,holders:[],idleMs:10**12,bytes:10**13,pressure}).allow;
  for(const actor of["sweep","collect"])expect(decideTicketOutputOwnershipV1({actor,status,tracked:[],writers:[]}).allow,`${actor} ${status} ${pressure}`).toBe(policyAllows);
  for(const actor of["ticket-close","purge-command"])expect(decideTicketOutputOwnershipV1({actor,status,tracked:[],writers:[]}).allow,`${actor} ${status}`).toBe(status==="closed");
 }
});

test("tracked files are found by git itself, a pathspec is taken literally, and a checkout without git has nothing tracked",async()=>{
 const root=scratch("git");
 try{
  expect(await gitTrackedBelowV1(root,join(root,"t","🗑️generated"))).toEqual([]);
  git(root,"init","-q");
  for(const file of["t[1]/🗑️generated/x.txt","t1/🗑️generated/y.txt","t[1]/🗑️generated/untracked.txt"]){mkdirSync(join(root,file,".."),{recursive:true});writeFileSync(join(root,file),"data");}
  git(root,"add","-f","t[1]/🗑️generated/x.txt","t1/🗑️generated/y.txt");
  expect(await gitTrackedBelowV1(root,join(root,"t[1]","🗑️generated"))).toEqual(["t[1]/🗑️generated/x.txt"]);
  expect(await gitTrackedBelowV1(root,join(root,"t1","🗑️generated"))).toEqual(["t1/🗑️generated/y.txt"]);
  expect(await gitTrackedBelowV1(root,join(root,"none","🗑️generated"))).toEqual([]);
  const broken=scratch("broken");
  try{mkdirSync(join(broken,".git"));expect(await gitTrackedBelowV1(broken,join(broken,"t"))).toBeNull();}finally{rmSync(broken,{recursive:true,force:true});}
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a registered writer keeps the folder while its process lives and the record of a dead process is removed on the read",()=>{
 const root=scratch("writers"),ticket=join(root,"tickets","a","b"),own={pid:process.pid,startMs:1};
 try{
  expect(liveTicketWritersV1(root,ticket)).toEqual([]);
  const mine=registerTicketWriterV1(root,ticket,"driver",{identity:own,now:()=>1234});
  const folder=ticketWriterFolderV1(root,ticket),record=JSON.parse(readFileSync(mine.path,"utf8"));
  expect(record).toEqual({version:1,pid:process.pid,startMs:1,ticket:"tickets/a/b",purpose:"driver",atMs:1234});
  expect(liveTicketWritersV1(root,ticket,{dead:()=>false})).toEqual([process.pid]);
  writeFileSync(join(folder,"9-9.json"),"{damaged");writeFileSync(join(folder,"8-8.json"),JSON.stringify({version:1,pid:8,startMs:8,pad:"x".repeat(policy.maximumWriterRecordBytes)}));
  expect(liveTicketWritersV1(root,ticket,{dead:()=>false})).toEqual([process.pid]);
  expect(liveTicketWritersV1(root,ticket,{dead:()=>true})).toEqual([]);
  expect(readdirSync(folder).filter(name=>name.startsWith(`${process.pid}-`))).toEqual([]);
  const real=registerTicketWriterV1(root,ticket,"real");
  expect(liveTicketWritersV1(root,ticket)).toEqual([process.pid]);
  real.release();
  expect(liveTicketWritersV1(root,ticket)).toEqual([]);
  writeFileSync(join(root,"file"),"x");
  expect(liveTicketWritersV1(join(root,"file"),ticket)).toBeNull();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the writer folder key is the one the independent oracle computes and the Go purge reads",()=>{
 for(const row of fixture.keys)expect(ticketWriterFolderV1("/r",`/r/${row.ticket}`).endsWith(`/ticket-writers/${row.key}`),row.ticket).toBe(true);
});

test("a refused folder costs no git call, a tracked file or a live writer refuses with a bilingual sentence that names them",async()=>{
 let calls=0;
 const base={root:"/r",ticketFolder:"/r/t",folder:"/r/t/🗑️generated",tracked:async()=>{calls++;return["t/🗑️generated/keep.md","t/🗑️generated/a.md","t/🗑️generated/b.md","t/🗑️generated/c.md"];},writers:()=>[]as number[]};
 expect((await guardTicketOutputV1({...base,actor:"sweep",status:"open"})).verdict).toEqual({allow:false,reason:"not-owner"});
 expect((await guardTicketOutputV1({...base,actor:"stranger",status:"closed"})).verdict.reason).toBe("not-owner");
 expect(calls).toBe(0);
 const tracked=await guardTicketOutputV1({...base,actor:"sweep",status:"closed"});
 expect(tracked.verdict).toEqual({allow:false,reason:"tracked"});expect(calls).toBe(1);
 const text=ticketOutputVerdictTextV1("sweep","t/🗑️generated","closed",tracked.verdict,{tracked:tracked.tracked});
 expect(text).toContain("version control tracks");expect(text).toContain("Versionsverwaltung");expect(text).toContain("keep.md, t/🗑️generated/a.md, t/🗑️generated/b.md");expect(text).not.toContain("c.md");
 const live=await guardTicketOutputV1({...base,tracked:async()=>[],writers:()=>[31,42],actor:"owner",status:"closed"});
 expect(live.verdict).toEqual({allow:false,reason:"writers-live"});
 expect(ticketOutputVerdictTextV1("owner","p","closed",live.verdict,{writers:live.writers})).toContain("pids 31, 42");
 expect((await guardTicketOutputV1({...base,tracked:async()=>[],actor:"ticket-close",status:"closed"})).verdict).toEqual({allow:true,reason:"permitted"});
 expect((await guardTicketOutputV1({...base,tracked:async()=>["t/🗑️generated/x"],actor:"ticket-close",status:"closed"})).verdict.allow).toBe(true);
});
