/** 🏠️ Contract: local outputs are cleared by one designated worker under an explicit policy: the decision table (language-agnostic fixture, checked against an independent Python oracle), the ticket status reader, the audit log, the refusal of every other deleter in both languages, and the live-process readers.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawn,spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{LOCAL_ONLY_POLICY_V1}from"../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts";
import schema from"../m174.json"with{type:"json"};
import fixture from"../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🏠️local-outputs/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import{LOCAL_OUTPUT_POLICY_V1 as policy,auditLocalOutputV1,decideLocalOutputRemovalV1,localOutputHoldersV1,localOutputTicketStatusV1,localOutputVerdictTextV1,openersV1,refuseForeignLocalOutputRemovalV1,ticketProcessesV1}from"../m170.ts";

test("the fixture satisfies the closed schema and the worker is the one the boundary names",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true}),check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
 expect(policy.owner).toBe(LOCAL_ONLY_POLICY_V1.owner);
});

test("every decision vector holds",()=>{
 for(const row of fixture.decisions)expect(decideLocalOutputRemovalV1(row.input as Parameters<typeof decideLocalOutputRemovalV1>[0]),row.name).toEqual({allow:row.allow,reason:row.reason as never});
});

test("every manifest vector holds",()=>{
 for(const row of fixture.manifests)expect(localOutputTicketStatusV1(row.text),row.name).toBe(row.status);
});

test("an open or unknown ticket is never removable, whatever the idle time, size and pressure",()=>{
 for(const status of["open","unknown"]as const)for(const pressure of[false,true])for(const idleMs of[0,policy.idleMilliseconds,10**12])for(const bytes of[0,policy.bigBytes,10**13])
  expect(decideLocalOutputRemovalV1({status,holders:[],idleMs,bytes,pressure}).allow).toBe(false);
});

test("the independent Python oracle reaches the same verdicts",()=>{
 const run=spawnSync("python3",["-I","/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🏠️local-outputs/🧪️tests/🐍️.py"],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("every reason has a distinct English and German text and the verdict names the pids of a held folder",()=>{
 for(const reason of schema.definitions.Reasons.enum){
  const en=localOutputVerdictTextV1("t/🗑️generated",{allow:false,reason},[7],"en"),de=localOutputVerdictTextV1("t/🗑️generated",{allow:false,reason},[7],"de");
  expect(en).not.toBe(de);expect(en).toContain("t/🗑️generated");expect(de).toContain("t/🗑️generated");
 }
 expect(localOutputVerdictTextV1("p",{allow:false,reason:"held"},[7,9],"en")).toContain("7, 9");
});

test("a deletion by any other component is refused, logged in both languages and leaves the folder alone",()=>{
 const root=mkdtempSync(join(tmpdir(),"local-outputs-"));
 try{
  const folder=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/T/🗑️generated");
  mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"x"),"x");
  const line=refuseForeignLocalOutputRemovalV1(root,folder,"workspace-cleanup",()=>Date.UTC(2026,10,28));
  expect(line).toContain("Refused");expect(line).toContain("Abgelehnt");expect(line).toContain("workspace-cleanup");
  expect(existsSync(join(folder,"x"))).toBe(true);
  const rows=readFileSync(join(root,...policy.auditPath),"utf8").trim().split("\n").map(row=>JSON.parse(row));
  expect(rows).toHaveLength(1);
  expect(rows[0]).toMatchObject({actor:"workspace-cleanup",outcome:"refused",reason:"foreign-actor",path:".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/T/🗑️generated",at:"2026-11-28T00:00:00.000Z"});
  expect(rows[0].text.en).not.toBe(rows[0].text.de);
  expect(refuseForeignLocalOutputRemovalV1(root,join(root,"src/a.ts"),"workspace-cleanup")).toBeUndefined();
  expect(refuseForeignLocalOutputRemovalV1(root,join(root,"..","elsewhere/🗑️generated"),"workspace-cleanup")).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the audit log rotates once at its size limit and a log that cannot be written is reported, never thrown",()=>{
 const root=mkdtempSync(join(tmpdir(),"local-outputs-"));
 try{
  const row={version:1 as const,at:"2026-11-28T00:00:00.000Z",actor:policy.owner,path:"p",outcome:"refused" as const,reason:"recent" as const,dryRun:false,text:{en:"a",de:"b"}};
  const file=join(root,...policy.auditPath);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"x".repeat(policy.auditMaxBytes+1));
  expect(auditLocalOutputV1(root,row)).toBeUndefined();
  expect(existsSync(file+".1")).toBe(true);expect(readFileSync(file,"utf8").trim().split("\n")).toHaveLength(1);
  writeFileSync(join(root,"blocked"),"file");
  const message=auditLocalOutputV1(join(root,"blocked"),row);
  expect(message).toContain("Prüfprotokoll");expect(message).toContain("audit log");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("a live process naming the ticket, or holding a file below the folder, is a holder; an unrelated folder has none",async()=>{
 const root=mkdtempSync(join(tmpdir(),"local-outputs-")),ticket=join(root,"🎫️T"),folder=join(ticket,"🗑️generated");
 mkdirSync(folder,{recursive:true});
 const named=spawn("sh",["-c","sleep 30; true",ticket],{stdio:"ignore"}),opener=spawn("sh",["-c","sleep 30; true"],{cwd:folder,stdio:"ignore"});
 try{
  await new Promise(done=>setTimeout(done,300));
  expect(await ticketProcessesV1(ticket)).toEqual([named.pid]);
  const opened=await openersV1(folder);
  expect(opened===null||opened.includes(opener.pid!)).toBe(true);
  const both=await localOutputHoldersV1(ticket,folder);
  expect(both===null||both.includes(named.pid!)).toBe(true);
  expect(await ticketProcessesV1(join(root,"🎫️OTHER"))).toEqual([]);
 }finally{named.kill();opener.kill();rmSync(root,{recursive:true,force:true});}
});
