/** 🖊️ Contract: a `repo` command that writes registers its process as a live writer of every ticket it works in (language-agnostic cases, checked against an independent Python oracle), the ownership guard sees that writer while the command runs and not after it, and the door of every invocation does it for the commands of the policy only.
 * @see ../🟦️.ts
 * @see ../../🛡️ticket-output-guard/🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{guardTicketOutputV1,liveTicketWritersV1}from"../../🛡️ticket-output-guard/🟦️.ts";
import catalog from"../../../🏗️build/⚙️operations/🔣️catalog.json"with{type:"json"};
import{runRepoInvocationV1}from"../../../🏗️build/🧭️invocation/🏃️run/🟦️.ts";
import{DRIVER_WRITERS_POLICY_V1 as policy,driverVerbV1,ticketFoldersOfInvocationV1,withDriverWritersV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const scratch=():string=>mkdtempSync(join(tmpdir(),"writers-"));
const fill=(root:string,text:string):string=>text.split("{root}").join(root);
const ticket=(root:string,folder:string):void=>{mkdirSync(join(root,...folder.split("/")),{recursive:true});writeFileSync(join(root,...folder.split("/"),policy.ticketManifest),"{}");};

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every case finds exactly the ticket folders of the fixture",()=>{
 for(const row of fixture.cases){
  const root=scratch();
  try{
   for(const folder of row.tickets)ticket(root,folder);
   const environment=Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,fill(root,value)]));
   expect(ticketFoldersOfInvocationV1({root,args:row.args.map(argument=>fill(root,argument)),environment,cwd:join(root,...row.cwd.split("/"))}),row.id).toEqual(row.folders);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the independent Python oracle finds the same folders",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("a writing command is a live writer of its ticket while it runs and the ownership guard refuses every cleanup meanwhile",async()=>{
 const root=scratch(),folder=fixture.cases[1]!.folders[0]!,absolute=join(root,...folder.split("/"));
 try{
  ticket(root,folder);
  let during=null as readonly number[]|null,guarded="";
  await withDriverWritersV1({root,args:["test-file","--json"],environment:{SEMIO_TICKET_DIR:folder},cwd:root},async()=>{
   during=liveTicketWritersV1(root,absolute);
   guarded=(await guardTicketOutputV1({root,ticketFolder:absolute,folder:join(absolute,"x"),actor:"sweep",status:"open",pressure:true,tracked:async()=>[]})).verdict.reason;
  });
  expect(during).toEqual([process.pid]);
  expect(guarded).toBe("writers-live");
  expect(liveTicketWritersV1(root,absolute)).toEqual([]);
  const after=await guardTicketOutputV1({root,ticketFolder:absolute,folder:join(absolute,"x"),actor:"sweep",status:"open",pressure:true,tracked:async()=>[]});
  expect(after.verdict).toEqual({allow:true,reason:"permitted"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the writer is released when the command fails and a command outside the policy registers nothing",async()=>{
 const root=scratch(),folder=fixture.cases[1]!.folders[0]!,absolute=join(root,...folder.split("/"));
 try{
  ticket(root,folder);
  await expect(withDriverWritersV1({root,args:["land"],environment:{SEMIO_TICKET_DIR:folder}},async()=>{throw new Error("boom");})).rejects.toThrow("boom");
  expect(liveTicketWritersV1(root,absolute)).toEqual([]);
  let seen=null as readonly number[]|null;
  await withDriverWritersV1({root,args:["claim","add"],environment:{SEMIO_TICKET_DIR:folder}},async()=>{seen=liveTicketWritersV1(root,absolute);});
  expect(seen).toEqual([]);
  await withDriverWritersV1({root,args:["--tool=nx","typecheck"],environment:{SEMIO_TICKET_DIR:folder}},async()=>{seen=liveTicketWritersV1(root,absolute);});
  expect(seen).toEqual([process.pid]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the command of an invocation skips the program word and the options; every command of the policy is an operation of the catalogue",()=>{
 expect(driverVerbV1(["repo","--tool=nx","test-file","a.ts"])).toBe("test-file");
 expect(driverVerbV1(["--json"])).toBeUndefined();
 expect(new Set(policy.verbs).size).toBe(policy.verbs.length);
 const names=catalog.operations.map(row=>row.name);
 for(const verb of policy.verbs)expect(names,verb).toContain(verb);
 for(const verb of["test-file","typecheck","land","run"])expect(policy.verbs).toContain(verb);
});

test("the door of every invocation registers the process for the commands that write and runs the body once",async()=>{
 const root=scratch(),folder=fixture.cases[1]!.folders[0]!,absolute=join(root,...folder.split("/"));
 try{
  ticket(root,folder);
  const seen:(readonly number[]|null)[]=[];
  await runRepoInvocationV1({root,args:["typecheck","--json",join(absolute,"x.ts")],environment:{SEMIO_LANGUAGE:"en"},execute:async()=>{seen.push(liveTicketWritersV1(root,absolute));}});
  await runRepoInvocationV1({root,args:["leases","status"],environment:{SEMIO_LANGUAGE:"en",SEMIO_TICKET_DIR:folder},execute:async()=>{seen.push(liveTicketWritersV1(root,absolute));}});
  expect(seen).toEqual([[process.pid],[]]);
  expect(liveTicketWritersV1(root,absolute)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
