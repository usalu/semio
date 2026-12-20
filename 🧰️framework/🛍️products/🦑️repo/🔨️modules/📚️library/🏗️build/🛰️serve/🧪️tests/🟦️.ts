/** 🛰️ Contract: `repo serve` runs a long-running launch under its own supervisor and gives every agent one machine-readable record to wait on: ready address, phase and first failure from a journal (language-agnostic scenarios, checked against an independent Python oracle and a JSON schema validator), a launch that writes no output fails fast, a dead supervisor never reads as running, and `wait` blocks with exit 0 / 1 / 3.
 * @see ../🟦️.ts
 * @see ../⌨️command/🟦️.ts
 * @see ../🥾️supervisor/🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawn,spawnSync}from"node:child_process";
import{appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{SERVE_POLICY_V1 as policy,SERVE_TEXTS_V1,appendServeEventV1,foldServeEventsV1,readServeRecordV1,serveClassifyLineV1,serveDirectoryV1,serveNameV1,serveSummaryTextV1,type ServeEventV1,type ServeFailureV1}from"../🟦️.ts";
import{runServeCommandV1,spawnServeSupervisorV1}from"../⌨️command/🟦️.ts";
import{probeServeAddressV1,superviseServeV1,type ServeLaunchV1}from"../🥾️supervisor/🟦️.ts";
import{createServer}from"node:net";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import journalRead from"./🧫️fixtures/journal-read.json"with{type:"json"};
import journalWatch from"./🧫️fixtures/journal-watch.json"with{type:"json"};
import nativeRoutes from"./🧫️fixtures/native-route.json"with{type:"json"};
import rootRetirement from"./🧫️fixtures/root-retirement.json"with{type:"json"};
import waits from"./🧫️fixtures/wait.json"with{type:"json"};
import logs from"./🧫️fixtures/logs.json"with{type:"json"};
import stop from"./🧫️fixtures/stop.json"with{type:"json"};
import startCommand from"./🧫️fixtures/start-command.json"with{type:"json"};
import stopSchema from"../⌨️command/🛑️stop/🔣️.json"with{type:"json"};
import{Database}from"bun:sqlite";

const scratch=():string=>mkdtempSync(join(tmpdir(),"serve-"));
const ajv=()=>new Ajv({strict:false,allowUnionTypes:true});
const node=(script:string):readonly string[]=>[process.execPath,"-e",script];
const launch=(name:string,argv:readonly string[],extra:Partial<ServeLaunchV1>={}):ServeLaunchV1=>({name,argv,cwd:tmpdir(),firstLogMs:20000,readyMs:20000,...extra});

test("the physical serve journal keeps first evidence before a start and skips torn entries",()=>{
 const directory=scratch(),database=new Database(":memory:"),log=join(directory,policy.logFile);
 try{
  writeFileSync(log,journalRead.log);
  const rows=journalRead.journal.map(row=>typeof row==="string"?row:JSON.stringify("logFile" in row?{...row,logFile:log}:row));
  writeFileSync(join(directory,policy.journalFile),rows.join("\n"));
  writeFileSync(join(directory,policy.heartbeatFile),String(journalRead.heartbeatAtMs));
  const record=readServeRecordV1(directory,journalRead.nowMs,pid=>pid===journalRead.supervisorPid);
  expect(record).toMatchObject(journalRead.expect);
  const first=database.query<{line:string},[string]>("SELECT json_extract(value,'$.line') AS line FROM json_each(?1) WHERE json_extract(value,'$.kind') = 'failure-line' ORDER BY CAST(key AS INTEGER) LIMIT 1").get(JSON.stringify(journalRead.journal.filter(row=>typeof row!=="string")));
  expect(record?.firstFailure).toBe(first?.line);
 }finally{database.close();rmSync(directory,{recursive:true,force:true});}
});

test("list exposes the current name and excludes retired generations",async()=>{
 const root=scratch(),database=new Database(":memory:"),lines:string[]=[];
 try{
  for(const name of rootRetirement.list.directories){
   const directory=serveDirectoryV1(root,name);
   mkdirSync(directory,{recursive:true});
   const logFile=join(directory,policy.logFile);
   writeFileSync(logFile,"");
   const started=journalRead.journal.find(row=>typeof row!=="string"&&row.kind==="started");
   writeFileSync(join(directory,policy.journalFile),JSON.stringify({...started,name,logFile})+"\n");
  }
  expect(await runServeCommandV1(root,["list","--json"],{environment:{SEMIO_LANG:"en"},write:line=>lines.push(line),alive:()=>true})).toBe(0);
  const names=JSON.parse(lines[0]!).serves.map((row:{name:string})=>row.name);
  const oracle=database.query<{name:string},[string]>("SELECT value AS name FROM json_each(?1) WHERE substr(value,1,1) != '.' ORDER BY value").all(JSON.stringify(rootRetirement.list.directories)).map(row=>row.name);
  expect(names).toEqual(rootRetirement.list.visible);
  expect(names).toEqual(oracle);
 }finally{database.close();rmSync(root,{recursive:true,force:true});}
});


test("live journal fixtures project only complete new rows",()=>{
 const db=new Database(":memory:");
 let pending="",delivered=0;
 const journal:ServeEventV1[]=[];
 try{
  for(const step of journalWatch){
   pending+=step.append;
   const complete=pending.split("\n");
   pending=complete.pop()!;
   const decoded=db.query<{row:string},[string]>("SELECT value AS row FROM json_each(?1) WHERE json_valid(value) ORDER BY CAST(key AS INTEGER)").all(JSON.stringify(complete)).map(({row})=>JSON.parse(row) as ServeEventV1);
   journal.push(...decoded);
   expect(decoded.map(row=>row.kind)).toEqual(step.newEvents);
   delivered+=step.newEvents.length;
   expect(journal.length).toBe(delivered);
   const record=foldServeEventsV1(journal,{nowMs:24,heartbeatAtMs:null,supervisorAlive:true});
   expect(record?.phase??null).toBe(step.phase);
  }
 }finally{db.close();}
});


test("public serve option refusals match the native ingress vectors",async()=>{
 const root=scratch(),db=new Database(":memory:");
 try{
  const catalog=schema.definitions.Messages.const.messages as Record<string,{en:string;de:string}>;
  const expected=db.query<{row:string},[string]>("SELECT value AS row FROM json_each(?1) WHERE json_type(value,'$.local') = 'array' ORDER BY CAST(key AS INTEGER)").all(JSON.stringify(nativeRoutes)).map(({row})=>JSON.parse(row) as {local:string[];record:{error:string;fields:Record<string,string>}});
  expect(expected).toHaveLength(nativeRoutes.filter(row=>"local" in row).length);
  for(const {local,record} of expected)for(const language of ["en","de"] as const){
   const text=catalog[record.error]![language].replace(/\{(\w+)\}/gu,(_,key:string)=>record.fields[key]!);
   await expect(runServeCommandV1(root,local,{environment:{SEMIO_LANGUAGE:language},write:()=>{}})).rejects.toThrow(text);
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("the fixture satisfies the closed schema",()=>{
 const check=ajv().compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every sample line is classified as the fixture says",()=>{
 for(const row of fixture.lines){const got=serveClassifyLineV1(row.line);expect({line:row.line,url:got.url,failure:got.failure}).toEqual({line:row.line,url:row.url,failure:row.failure});}
});

test("every journal scenario folds to the expected phase, address, first failure and reason",()=>{
 for(const scenario of fixture.scenarios){
  const record=foldServeEventsV1(scenario.events as ServeEventV1[],{nowMs:scenario.now,heartbeatAtMs:scenario.heartbeatAtMs,supervisorAlive:scenario.supervisorAlive});
  expect({id:scenario.id,phase:record?.phase,url:record?.url,firstFailure:record?.firstFailure,failure:record?.failure}).toEqual({id:scenario.id,...scenario.expect});
 }
});

test("a record validates against the closed record schema",()=>{
 const check=ajv().compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"});
 for(const scenario of fixture.scenarios){
  const record=foldServeEventsV1(scenario.events as ServeEventV1[],{nowMs:scenario.now,heartbeatAtMs:scenario.heartbeatAtMs,supervisorAlive:scenario.supervisorAlive});
  expect(check(record),scenario.id+" "+JSON.stringify(check.errors)).toBe(true);
 }
});

test("the python oracle agrees with the fixture",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 if(run.error!==undefined)return;
 expect(run.stdout+run.stderr).toBe("");expect(run.status).toBe(0);
});

test("every text of the catalog exists in English and German with the same placeholders",()=>{
 const messages=schema.definitions.Messages.const.messages as Record<string,{en:string;de:string}>,holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
 for(const[key,row]of Object.entries(messages)){expect(row.en.length,key).toBeGreaterThan(0);expect(row.de.length,key).toBeGreaterThan(0);expect(holes(row.de),key).toEqual(holes(row.en));}
 expect(SERVE_TEXTS_V1).toBeDefined();
});

test("every declared serve failure renders with the fields of its own localized message",()=>{
 const scenario=fixture.scenarios.find(scenario=>scenario.expect.failure==="ready-timeout")!;
 const failed=foldServeEventsV1(scenario.events as ServeEventV1[],{nowMs:scenario.now,heartbeatAtMs:scenario.heartbeatAtMs,supervisorAlive:scenario.supervisorAlive})!;
 const messages=schema.definitions.Messages.const.messages as Record<string,{en:string;de:string}>;
 for(const failure of policy.failureReasons as readonly ServeFailureV1[]){
  for(const locale of ["en","de"] as const){
   const reason=messages["reason."+failure]![locale].replace("{code}","17");
   expect(serveSummaryTextV1({...failed,failure,exitCode:17},locale),failure).toContain(reason);
  }
 }
});

test("a name is the target as a slug, an explicit name must be valid",()=>{
 expect(serveNameV1("@semio-tech/semio-tech-play:serve")).toBe("semio-tech-semio-tech-play-serve");
 expect(serveNameV1("x","play")).toBe("play");
 expect(serveNameV1("x","Bad Name")).toBeUndefined();
 expect(serveNameV1("x","../escape")).toBeUndefined();
});

test("the supervisor records the ready address, the first failure line and the exit of a real child",async()=>{
 const directory=scratch();
 try{
  const code=await superviseServeV1(directory,launch("ok",node("console.log('Error: boom');console.log('\\u001b[32mLocal: http://localhost:5199/\\u001b[0m');setTimeout(()=>process.exit(3),200)")),{heartbeatMs:50,probe:async()=>true});
  const record=readServeRecordV1(directory,Date.now(),()=>true)!;
  expect(code).toBe(1);
  expect(record.url).toBe("http://localhost:5199/");
  expect(record.firstFailure).toBe("Error: boom");
  expect(record.phase).toBe("failed");expect(record.failure).toBe("exited");expect(record.exitCode).toBe(3);
  expect(readFileSync(join(directory,policy.logFile),"utf8")).toContain("http://localhost:5199/");
  expect(readFileSync(join(directory,policy.journalFile),"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line).kind)).toEqual(expect.arrayContaining(["started","spawned","output","failure-line","ready","exited"]));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a launch that writes no output fails fast as no-log and its process ends",async()=>{
 const directory=scratch(),begun=Date.now();
 try{
  const code=await superviseServeV1(directory,launch("silent",node("setInterval(()=>{},1000)"),{firstLogMs:400}),{heartbeatMs:50});
  const record=readServeRecordV1(directory,Date.now(),()=>true)!;
  expect(code).toBe(1);expect(record.phase).toBe("failed");expect(record.failure).toBe("no-log");
  expect(Date.now()-begun).toBeLessThan(15000);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an unwritable log fails at once as log-unwritable and a missing program as spawn-error",async()=>{
 const root=scratch();
 try{
  writeFileSync(join(root,"file"),"");
  const blocked=join(root,"file","nested");
  expect(await superviseServeV1(blocked,launch("blocked",node("0")))).toBe(1);
  expect(readServeRecordV1(blocked,Date.now(),()=>true)).toBeUndefined();
  const directory=join(root,"missing");
  expect(await superviseServeV1(directory,launch("missing",["serve-test-no-such-program-xyz"]),{heartbeatMs:50})).toBe(1);
  expect(readServeRecordV1(directory,Date.now(),()=>true)!.failure).toBe("spawn-error");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a launch that never becomes ready fails as ready-timeout and keeps the last line",async()=>{
 const directory=scratch();
 try{
  await superviseServeV1(directory,launch("slow",node("console.log('Compiling');setInterval(()=>{},1000)"),{readyMs:600}),{heartbeatMs:50});
  const record=readServeRecordV1(directory,Date.now(),()=>true)!;
  expect(record.failure).toBe("ready-timeout");expect(record.firstFailure).toBe("Compiling");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

async function commandLines(root:string,args:readonly string[],extra:Partial<Parameters<typeof runServeCommandV1>[2]>={}):Promise<{exit:number;lines:string[];progress:string[]}>{
 const lines:string[]=[],progress:string[]=[];
 try{const exit=await runServeCommandV1(root,args,{environment:{SEMIO_LANGUAGE:"en"},write:line=>lines.push(line),progress:line=>progress.push(line),...extra});return{exit,lines,progress};}
 catch(error){return{exit:2,lines:[(error as Error).message],progress};}
}

test("unknown serve queries share the bilingual usage refusal",async()=>{
 const {default:fixture}=await import("./🧫️fixtures/unknown-views.json",{with:{type:"json"}}),root=scratch();
 try{
  for(const language of ["en","de"] as const)for(const [command,...flags] of fixture.args){
   const outcome=await commandLines(root,[command!,fixture.name,...flags],{environment:{SEMIO_LANGUAGE:language}});
   expect(outcome).toEqual({exit:fixture.exit,lines:[fixture.messages[language]],progress:[]});
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("start --wait-ready on a detached real supervisor blocks until the address is printed, then stop ends it",async()=>{
 const root=scratch();
 try{
  const name="e2e",directory=serveDirectoryV1(root,name);
  mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"launch.json"),JSON.stringify(launch(name,node("console.log('boot');const s=require('net').createServer().listen(0,'127.0.0.1',()=>setTimeout(()=>console.log('Local: http://127.0.0.1:'+s.address().port+'/'),300))"))));
  spawnServeSupervisorV1(directory,{...process.env});
  const waited=await commandLines(root,["wait",name,"--timeout=30","--json"]);
  expect(waited.exit).toBe(0);
  const url=JSON.parse(waited.lines.join("\n")).url as string;
  expect(url).toMatch(/^http:\/\/127\.0\.0\.1:[0-9]+\/$/u);
  const status=await commandLines(root,["status",name]);
  expect(status.lines[0]).toBe("e2e: ready at "+url);
  const stopped=await commandLines(root,["stop",name,"--timeout=20"]);
  expect(stopped.exit).toBe(0);expect(stopped.lines[0]).toBe("e2e stopped");
  expect(readServeRecordV1(directory,Date.now())!.phase).toBe("stopped");
  expect((await commandLines(root,["logs",name,"--tail=5"])).lines.join("\n")).toContain("http://127.0.0.1:");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("start puts the repo run of the target under the supervisor, reuses a live one and refuses another command under the same name",async()=>{
 const root=scratch(),started:string[][]=[];
 try{
  const spawnSupervisor=(directory:string)=>{
   const file=JSON.parse(readFileSync(join(directory,"launch.json"),"utf8")) as ServeLaunchV1;
   started.push([...file.argv]);
   const[program,...words]=node("console.log('http://localhost:5301/');setInterval(()=>{},1000)");
   void superviseServeV1(directory,file,{heartbeatMs:50,probe:async()=>true,spawnChild:((_command:string,_args:readonly string[],options:object)=>spawn(program!,words,options)) as typeof spawn});
   return undefined;
  };
  const first=await commandLines(root,["start","@semio-tech/semio-tech-play:serve","--name=play","--wait-ready","--timeout=30"],{spawnSupervisor});
  expect(first.exit).toBe(0);expect(first.lines).toEqual(["play: ready at http://localhost:5301/"]);
  expect(started[0]!.slice(-5)).toEqual(["--repo",root,"run","@semio-tech/semio-tech-play:serve","--output=stream"]);
  const again=await commandLines(root,["start","@semio-tech/semio-tech-play:serve","--name=play","--wait-ready"],{spawnSupervisor});
  expect(again.exit).toBe(0);expect(started.length).toBe(1);expect(again.progress[0]).toContain("already runs");
  const other=await commandLines(root,["start","@semio-tech/semio-tech-play:build","--name=play"],{spawnSupervisor});
  expect(other.exit).toBe(2);expect(other.lines[0]).toContain("already runs a different command");
  expect((await commandLines(root,["stop","play","--timeout=20"])).exit).toBe(0);
  const list=await commandLines(root,["list","--json"]);
  expect(JSON.parse(list.lines.join("\n")).serves[0].phase).toBe("stopped");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("wait answers failed with the first failure (exit 1), timed out (exit 3) and unknown (exit 2), in German too",async()=>{
 const root=scratch();
 try{
  const failedDirectory=serveDirectoryV1(root,"bad"),waitingDirectory=serveDirectoryV1(root,"slow");
  appendServeEventV1(failedDirectory,{kind:"started",atMs:Date.now(),name:"bad",argv:["x"],supervisorPid:1,logFile:join(failedDirectory,"output.log")});
  appendServeEventV1(failedDirectory,{kind:"failure-line",atMs:Date.now(),line:"Error: EADDRINUSE"});
  appendServeEventV1(failedDirectory,{kind:"exited",atMs:Date.now(),code:1,signal:null,line:"x"});
  const failed=await commandLines(root,["wait","bad"]);
  expect(failed.exit).toBe(1);expect(failed.lines[0]).toBe("bad: failed (the process ended with code 1); first failure: Error: EADDRINUSE");
  const german=await commandLines(root,["wait","bad"],{environment:{SEMIO_LANGUAGE:"de"}});
  expect(german.lines[0]).toBe("bad: fehlgeschlagen (der Prozess endete mit Code 1); erster Fehler: Error: EADDRINUSE");
  appendServeEventV1(waitingDirectory,{kind:"started",atMs:Date.now(),name:"slow",argv:["x"],supervisorPid:process.pid,logFile:join(waitingDirectory,"output.log")});
  writeFileSync(join(waitingDirectory,policy.heartbeatFile),String(Date.now()));
  let clock=Date.now();
  const timed=await commandLines(root,["wait","slow","--timeout=2"],{now:()=>clock,sleep:async()=>{clock+=1000;writeFileSync(join(waitingDirectory,policy.heartbeatFile),String(clock));}});
  expect(timed.exit).toBe(3);expect(timed.lines[0]).toContain("slow is not ready after 2 s");
  const unknown=await commandLines(root,["wait","nothing"]);
  expect(unknown.exit).toBe(2);expect(unknown.lines[0]).toContain("No serve named nothing");
  expect((await commandLines(root,["wait","../x"])).exit).toBe(2);
  expect((await commandLines(root,["bogus"])).exit).toBe(2);
  expect((await commandLines(root,["start","x","--wat"])).exit).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("cooperative serve stop reports timeout or unproven custody without signaling recorded pids",async()=>{
 const sql=new Database(":memory:");
 try{
  for(const row of stop.cooperative){
   const root=scratch(),signaled:number[]=[],at=Date.now();
   let now=at;
   try{
    const directory=serveDirectoryV1(root,"orphan"),argv=["service","one"];
    appendServeEventV1(directory,{kind:"started",atMs:at,name:"orphan",argv,supervisorPid:2147483000,logFile:join(directory,"output.log")});
    appendServeEventV1(directory,{kind:"spawned",atMs:at,childPid:4321});
    if(row.launch!=="missing")writeFileSync(join(directory,policy.launchFile),JSON.stringify({name:"orphan",argv:row.launch==="same"?argv:["service","other"]}));
    if(row.native)writeFileSync(join(directory,policy.stopCustodyFile),"{}");
    const journal=join(directory,policy.journalFile);
    let unchanged=readFileSync(journal,"utf8");
    const controls={now:()=>now,alive:()=>row.transition!=="vanishes"||now===at,sleep:async(milliseconds:number)=>{
     now+=milliseconds;
     if(row.transition!=="none"){
      appendServeEventV1(directory,{kind:"stop-requested",atMs:now});
      if(row.transition==="stopped")appendServeEventV1(directory,{kind:"exited",atMs:now,code:0});
      unchanged=readFileSync(journal,"utf8");
     }
    },terminate:(pid:number)=>signaled.push(pid)};
    const done=await commandLines(root,["stop","orphan","--json","--timeout=1"],controls);
    const independent=sql.query("select case when ?1 <> 'same' or ?2 or ?3 = 'vanishes' then 1 when ?3 = 'stopped' then 0 else 3 end as code, (?1 = 'same' and not ?2) as requested").get(row.launch,Number(row.native),row.transition);
    expect(independent).toEqual({code:row.code,requested:Number(row.requested)});
    expect(done.exit).toBe(row.code);
    const output=JSON.parse(done.lines[0]!);
    if(row.outcome==="stopped")expect(output.phase).toBe("stopped");
    else{
     const validate=ajv().compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/StopPending"});
     expect(validate(output),JSON.stringify(validate.errors)).toBe(true);
     expect(output.stop).toBe(row.outcome);
     expect(output.record.phase).not.toBe("stopped");
    }
    expect(existsSync(join(directory,policy.stopFile))).toBe(row.requested);
    expect(signaled).toEqual([]);
    expect(readFileSync(journal,"utf8")).toBe(unchanged);
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }finally{sql.close();}
});

test("a printed address that nothing listens on is not ready: the TCP probe fails the launch as ready-timeout, a listening one is ready",async()=>{
 const directory=scratch();
 try{
  await superviseServeV1(directory,launch("ghost",node("console.log('Local: http://127.0.0.1:1/');setInterval(()=>{},1000)"),{readyMs:700}),{heartbeatMs:50,probeMs:50});
  const record=readServeRecordV1(directory,Date.now(),()=>true)!;
  expect(record.failure).toBe("ready-timeout");expect(record.url).toBeNull();
 }finally{rmSync(directory,{recursive:true,force:true});}
 const server=createServer().listen(0,"127.0.0.1");
 await new Promise(resolve=>server.once("listening",resolve));
 const port=(server.address() as{port:number}).port;
 try{
  expect(await probeServeAddressV1(`http://127.0.0.1:${port}/x`)).toBe(true);
  expect(await probeServeAddressV1(`http://0.0.0.0:${port}/`)).toBe(true);
  expect(await probeServeAddressV1("http://127.0.0.1:1/",300)).toBe(false);
  expect(await probeServeAddressV1("not a url")).toBe(false);
 }finally{server.close();}
});

test("the detached supervisor entry runs under node as well as under bun",()=>{
 const found=spawnSync("node",["--version"],{encoding:"utf8"});
 if(found.error!==undefined||Number.parseInt(found.stdout.slice(1))<24)return;
 const directory=scratch();
 try{
  writeFileSync(join(directory,"launch.json"),JSON.stringify(launch("node",["node","-e","const s=require('net').createServer().listen(0,'127.0.0.1',()=>{console.log('Local: http://127.0.0.1:'+s.address().port+'/');setTimeout(()=>process.exit(0),400)})"])));
  const run=spawnSync("node",[join(import.meta.dir,"..","🥾️supervisor","🟦️.ts"),directory],{encoding:"utf8",timeout:50000});
  expect(run.stderr).toBe("");expect(run.status).toBe(0);
  const record=readServeRecordV1(directory,Date.now(),()=>true)!;
  expect(record.url).toMatch(/^http:\/\/127\.0\.0\.1:[0-9]+\/$/u);expect(record.exitCode).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);

test("the wait contract agrees with native cases and the Ajv record oracle",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_SERVE_TEST_DIRECTORY??tmpdir(),"serve-wait-"));
 const check=ajv().compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"});
 try{
  for(const row of waits.cases){
   const directory=serveDirectoryV1(root,row.name);
   mkdirSync(directory,{recursive:true});
   const output:string[]=[],progress:string[]=[],controller=new AbortController();
   let now=1000;
   const append=(kind:ServeEventV1["kind"])=>appendServeEventV1(directory,{
    kind,atMs:now,...kind==="started"?{name:row.name,argv:[],supervisorPid:42,logFile:join(directory,"output.log")}:{},
    ...kind==="failed"?{reason:"exited" as const}:{},...kind==="exited"?{code:0}:{},...kind==="ready"?{url:"http://localhost:19191"}:{},
   });
   if(!row.noJournal){append("started");for(const kind of row.journal??[])append(kind as ServeEventV1["kind"]);}
   const exit=await runServeCommandV1(root,["wait",row.name,"--json","--timeout",String(row.timeout??3)],{
    environment:{SEMIO_LANGUAGE:"en"},write:line=>output.push(line),progress:line=>progress.push(line),now:()=>now,alive:()=>true,signal:controller.signal,
    sleep:async milliseconds=>{now+=milliseconds;if(row.interrupt)controller.abort();for(const kind of row.afterProgress??[])append(kind as ServeEventV1["kind"]);},
   });
   expect(exit,row.name).toBe(row.exit);
   expect(progress,row.name).toEqual(row.progress.map(phase=>row.name+": "+phase));
   if(row.interrupt){expect(output,row.name).toEqual([]);continue;}
   const {timeout,...record}=JSON.parse(output[0]!);
   expect(timeout,row.name).toBe(row.timeout===undefined?undefined:true);
   if(row.phase){expect(record.phase,row.name).toBe(row.phase);expect(check(record),row.name).toBe(true);}
   else expect(record,row.name).toEqual({});
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("serve logs tail matches the native cases and the streaming UTF-8 oracle",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_SERVE_TEST_DIRECTORY??tmpdir(),"serve-logs-"));
 const directory=serveDirectoryV1(root,"fixture");
 try{
  mkdirSync(directory,{recursive:true});
  const logFile=join(directory,"output.log");
  writeFileSync(logFile,logs.initial);
  appendServeEventV1(directory,{kind:"started",name:"fixture",atMs:1000,argv:["repo"],supervisorPid:42,logFile});
  for(const row of logs.tail){
   const lines:string[]=[];
   expect(await runServeCommandV1(root,["logs","fixture","--tail",String(row.count)],{
    environment:{SEMIO_LANGUAGE:"en"},write:line=>lines.push(line),now:()=>1000,alive:()=>true,
   })).toBe(0);
   expect(lines.map(line=>line+"\n").join("")).toBe(row.output);
  }
  const decoder=new TextDecoder();
  const body=logs.follow.chunks.map(chunk=>decoder.decode(Uint8Array.from(chunk),{stream:true})).join("")+decoder.decode();
  expect(logs.follow.initial+body.split("\n").filter(Boolean).map(line=>line+"\n").join("")).toBe(logs.follow.output);
  for(const row of logs.stream){
   const lines=new TextDecoder().decode(new TextEncoder().encode(row.input)).split("\n");
   const pending=lines.pop();
   if("refused" in row){expect(row.cut&&lines.length===0).toBe(true);continue;}
   expect(row.cut?lines.slice(1):lines).toEqual(row.complete);
   expect(pending).toBe(row.pending);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("serve logs and size use the file in the generation instead of the event hint",async()=>{
 const root=scratch(),fixture=logs.authority,directory=serveDirectoryV1(root,fixture.name);
 const hint=join(root,"different-generation.log"),file=join(directory,policy.logFile),oracle=new Database(":memory:");
 try{
  mkdirSync(directory,{recursive:true});
  writeFileSync(hint,fixture.hint);
  writeFileSync(file,fixture.original);
  appendServeEventV1(directory,{kind:"started",name:fixture.name,atMs:1000,argv:["repo"],supervisorPid:42,logFile:hint});
  const expected=oracle.query<{bytes:number;output:string},[string]>("SELECT length(CAST(json_extract(?1,'$.original') AS BLOB)) AS bytes,json_extract(?1,'$.original') AS output").get(JSON.stringify(fixture))!;
  expect(readServeRecordV1(directory,1000,()=>true)).toMatchObject({logFile:file,logBytes:expected.bytes});
  const lines:string[]=[];
  const run=()=>runServeCommandV1(root,["logs",fixture.name],{environment:{SEMIO_LANGUAGE:"en"},write:line=>lines.push(line),now:()=>1000,alive:()=>true});
  expect(await run()).toBe(0);
  expect(lines.join("\n")+"\n").toBe(expected.output);
  rmSync(file);
  mkdirSync(file);
  expect(await run()).toBe(1);
  expect(lines.join("\n")).not.toContain(fixture.hint.trim());
 }finally{oracle.close();rmSync(root,{recursive:true,force:true});}
});

test("the private serve stop custody fixture agrees with the SQLite oracle",()=>{
 const accepts=ajv().compile(stopSchema);
 expect(accepts(stop.receipt)).toBe(true);
 expect(accepts({...stop.receipt,child:null})).toBe(false);
 expect(accepts({...stop.receipt,supervisor:{pid:0,startMs:300}})).toBe(false);
 expect(accepts({...stop.receipt,supervisor:{pid:41,startMs:300,extra:true}})).toBe(false);
 const db=new Database(":memory:");
 try{
  const decide=db.query(`WITH input AS (
   SELECT json(?1) c, json(?2) r
  ), decision AS (
   SELECT CASE
    WHEN c ->> '$.initial' = 'missing' THEN 'unproven'
    WHEN c ->> '$.initial' = 'terminal' THEN 'terminal'
    WHEN c ->> '$.cancelAt' = 1 THEN 'interrupted'
    WHEN c ->> '$.receipt' != 1
      OR c ->> '$.childPid' IS NOT r ->> '$.child.pid'
      OR c ->> '$.supervisorLive.pid' IS NOT r ->> '$.supervisor.pid'
      OR c ->> '$.supervisorLive.startMs' IS NOT r ->> '$.supervisor.startMs'
      OR c ->> '$.supervisorLive.bootAtMs' IS NOT r ->> '$.bootAtMs'
      OR c ->> '$.childLive.pid' IS NOT r ->> '$.child.pid'
      OR c ->> '$.childLive.startMs' IS NOT r ->> '$.child.startMs'
      OR c ->> '$.childLive.bootAtMs' IS NOT r ->> '$.bootAtMs'
      OR c ->> '$.relation' IS NOT 'inside' THEN 'unproven'
    WHEN c ->> '$.latest' = 'terminal' THEN 'terminal'
    WHEN c ->> '$.cancelAt' = 2 THEN 'interrupted'
    WHEN c ->> '$.latest' != 'same' THEN 'unproven'
    ELSE 'terminated'
   END outcome FROM input
  ) SELECT outcome, (outcome='terminated') signals FROM decision`);
  for(const row of stop.cases){
   expect(decide.get(JSON.stringify(row),JSON.stringify(stop.receipt)),row.name).toEqual({outcome:row.outcome,signals:row.signals});
  }
 }finally{db.close();}
});

test("public serve start binds the exact run arguments and worker deadlines",async()=>{
 const root=scratch();
 try{
  const oracle=spawnSync("python3",["-I","-c",`import argparse,json,re,sys

parser=argparse.ArgumentParser()
for flag in ("name","tool","ready-pattern"): parser.add_argument("--"+flag)
parser.add_argument("--first-log-timeout",type=float,default=60)
parser.add_argument("--timeout",type=float,default=900)
parser.add_argument("--json",action="store_true")
parser.add_argument("--wait-ready",action="store_true")
parser.add_argument("target")
for case in json.load(sys.stdin):
    args=case["arguments"]
    index=args.index("--") if "--" in args else len(args)
    parsed=parser.parse_args(args[:index])
    slug=re.sub(r"-+$","",re.sub(r"^[^a-z0-9]+","",re.sub(r"[^a-z0-9._-]+","-",parsed.target.lower())))[:64]
    run=["--repo","<root>","run",parsed.target]+(["--tool="+parsed.tool] if parsed.tool else [])+["--output=stream"]
    if index+1<len(args): run.extend(args[index:])
    print(json.dumps({"name":parsed.name or slug,"argumentsOfRun":run,"firstLogMs":int(parsed.first_log_timeout*1000),"readyMs":int(max(900,parsed.first_log_timeout)*1000),"pattern":parsed.ready_pattern},ensure_ascii=False))
`],{input:JSON.stringify(startCommand.cases),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  const predictions=oracle.stdout.trim().split("\n").map(line=>JSON.parse(line));
  for(const [index,vector] of startCommand.cases.entries()){
   let captured:ServeLaunchV1|undefined;
   const request=await commandLines(root,["start",...vector.arguments],{
    environment:{SEMIO_LANGUAGE:"en",SEMIO_REPO_BINARY:"/fixture/repo"},
    spawnSupervisor:directory=>{
     captured=JSON.parse(readFileSync(join(directory,policy.launchFile),"utf8")) as ServeLaunchV1;
     appendServeEventV1(directory,{kind:"started",atMs:Date.now(),name:captured.name,argv:captured.argv,supervisorPid:process.pid,logFile:join(directory,"output.log")});
     return undefined;
    },
   });
   expect(request.exit).toBe(0);
   expect(captured).toBeDefined();
   expect({name:captured!.name,argumentsOfRun:captured!.argv.slice(1).map(word=>word===root?"<root>":word),firstLogMs:captured!.firstLogMs,readyMs:captured!.readyMs,pattern:captured!.readyPattern??null}).toEqual({
    name:vector.name,argumentsOfRun:vector.argumentsOfRun,firstLogMs:vector.firstLogMs,readyMs:vector.readyMs,pattern:vector.pattern,
   });
   expect(predictions[index]).toEqual({name:vector.name,argumentsOfRun:vector.argumentsOfRun,firstLogMs:vector.firstLogMs,readyMs:vector.readyMs,pattern:vector.pattern});
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the script start cannot replace a native or unproven generation",async()=>{
 const root=scratch(),name="occupied",directory=serveDirectoryV1(root,name);
 try{
  for(const native of [true,false]){
   mkdirSync(directory,{recursive:true});
   const evidence=join(directory,native?policy.stopCustodyFile:policy.journalFile);
   writeFileSync(evidence,"preserve");
   let spawned=false;
   const answer=await commandLines(root,["start","fixture:serve","--name",name],{spawnSupervisor:()=>{spawned=true;return undefined;}});
   expect(answer.exit).toBe(2);
   expect(spawned).toBe(false);
   expect(readFileSync(evidence,"utf8")).toBe("preserve");
   rmSync(directory,{recursive:true,force:true});
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("serve lifecycle occupancy fixture never retires an active or unproven generation",()=>{
 const db=new Database(":memory:");
 try{
  const action=db.query("select case when ?1 then case when ?2 then 'retire' else 'wait' end else case when ?3 then 'reuse' else 'conflict' end end as action");
  for(const row of startCommand.occupancy){
   expect(action.get(Number(row.terminal),Number(row.retireable),Number(row.same))).toEqual({action:row.action});
  }
 }finally{db.close();}
});

test("serve stop waits for a recorded exit and refuses invalid or unowned terminal evidence",async()=>{
 const sql=new Database(":memory:");
 try{
  for(const row of stop.terminalEvidence){
   const root=scratch(),start=Date.now(),directory=serveDirectoryV1(root,row.name),argv=["service","one"];
   let now=start,slept=false;
   const event=(kind:string):ServeEventV1=>{
    if(kind==="started")return{kind,atMs:now,name:row.name,argv,supervisorPid:row.supervisor,logFile:join(directory,"output.log")};
    if(kind==="spawned")return{kind,atMs:now,childPid:4321};
    if(kind==="failed")return{kind,atMs:now,reason:"ready-timeout"};
    if(kind==="stop-requested")return{kind,atMs:now};
    return{kind:"exited",atMs:now,code:null,signal:"SIGTERM"};
   };
   const journal=join(directory,policy.journalFile);
   try{
    for(const kind of row.before){
     if(kind==="torn-exited")appendFileSync(journal,JSON.stringify(event(kind)));
     else appendServeEventV1(directory,event(kind));
    }
    if(row.launch)writeFileSync(join(directory,policy.launchFile),JSON.stringify({name:row.name,argv}));
    if(row.native)writeFileSync(join(directory,policy.stopCustodyFile),"{}");
    let expected=readFileSync(journal,"utf8");
    const result=await commandLines(root,["stop",row.name,"--json","--timeout=1"],{
     now:()=>now,alive:pid=>typeof pid==="number"&&pid>0,sleep:async milliseconds=>{
      now+=milliseconds;
      if(!slept&&row.after==="exited"){appendServeEventV1(directory,event(row.after));expected=readFileSync(journal,"utf8");}
      slept=true;
     },
    });
    const independent=sql.query("select case when not ?1 or ?2 or ?3 <= 0 or json_extract(?4,'$[0]') <> 'started' then 1 when exists(select 1 from json_each(?4) where value='exited') or ?5 = 'exited' then 0 else 3 end as code")
     .get(Number(row.launch),Number(row.native),row.supervisor,JSON.stringify(row.before),row.after);
    expect(independent,row.name).toEqual({code:row.exit});
    expect(result.exit,row.name).toBe(row.exit);
    const output=JSON.parse(result.lines[0]!);
    expect(output.stop??output.phase,row.name).toBe(row.outcome);
    expect(slept,row.name).toBe(row.sleep);
    expect(readFileSync(journal,"utf8"),row.name).toBe(expected);
    expect(existsSync(join(directory,policy.stopFile)),row.name).toBe(false);
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }finally{sql.close();}
});
