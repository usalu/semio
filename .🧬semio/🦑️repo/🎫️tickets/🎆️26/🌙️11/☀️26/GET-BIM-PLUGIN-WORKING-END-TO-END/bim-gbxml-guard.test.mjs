import {Database} from "bun:sqlite";
import {test, expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {guardDecisionV1, startGbxmlGuardV1, processRowsV1, waitForGbxmlResultV1, watchGbxmlActorTerminalV1} from "./bim-gbxml-guard.mjs";
const fixture=JSON.parse(readFileSync(new URL("./bim-gbxml-guard-fixture.json",import.meta.url),"utf8"));
test("host guard agrees with independent fixture and rejects stale samples",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-gbxml-guard-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const row of fixture.cases){expect(guardDecisionV1(row.state,row.now),row.id).toBe(row.expected);expect(expected[row.id]).toBe(row.expected)}
});

import {EventEmitter} from "node:events";
import {mkdtempSync,readFileSync as read,rmSync} from "node:fs";
import {join} from "node:path";
test("samples targets and closes its dedicated browser when pressure rises",async()=>{
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl");
 const root=new EventEmitter();root.detach=async()=>{};root.send=async(method,args)=>{
  if(method==="Target.getTargets")return {targetInfos:[{targetId:"owned",type:"page",url:"http://local"}]};
  if(method==="Target.attachToTarget")return {sessionId:"session"};
  if(method==="Target.sendMessageToTarget"){const {id}=JSON.parse(args.message);queueMicrotask(()=>root.emit("Target.receivedMessageFromTarget",{sessionId:"session",message:JSON.stringify({id,result:{usedSize:11,totalSize:22}})}));return {}}
 };
 let calls=0,closed=0,contextClosed=0;const state=()=>({atMs:Date.now(),host:{availableMegabytes:5000,pressure:++calls===1?"normal":"warn",swapOutMegabytesPerSecond:calls===1?0:50}});
 const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{contextClosed++}}),evaluate:async()=>[{label:"gbXML"}]});
 try{const stop=await startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:async()=>{closed++}},page,readState:state,logPath:path,intervalMs:20,readProcessRows:async()=>[{pid:process.pid,ppid:1,name:"bun",kilobytes:7}],footprint:()=>9000});for(let i=0;i<257;i++)page.emit("console",{text:()=>"bim-export-gbxml-surfaces actor=1"});page.emit("console",{text:()=>"[TRACE] guest linear memory turn=7 bytes=12345 delta=0"});await new Promise(r=>setTimeout(r,70));await expect(stop()).rejects.toThrow("pressure");expect(closed).toBe(1);expect(contextClosed).toBe(0);const events=read(path,"utf8").trim().split("\n").map(JSON.parse);expect(events.some(x=>x.kind==="sample"&&x.targets[0].heap.usedSize===11)).toBe(true);expect(events.find(x=>x.kind==="processes").rows[0].footprintBytes).toBe(9000);expect(events.find(x=>x.kind==="protective-close").reason).toBe("pressure");expect(events.find(x=>x.kind==="browser-close").status).toBe("closed");expect(events.some(x=>x.kind==="actor-progress"&&x.message.includes("surfaces"))).toBe(true);expect(events.find(x=>x.kind==="guest-memory").message).toContain("bytes=12345");expect(events.find(x=>x.kind==="protective-close").lastGuestMemory.message).toContain("bytes=12345");expect(events.find(x=>x.kind==="protective-close").stage).toBe("bim-export-gbxml-surfaces");}finally{rmSync(dir,{recursive:true,force:true})}
});

test("missing warden state closes the owned browser before export",async()=>{
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl"),root=new EventEmitter();root.detach=async()=>{};let closed=0,contextClosed=0;
 const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{contextClosed++}})});
 try{await expect(startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:async()=>{closed++}},page,readState:()=>null,logPath:path})).rejects.toThrow("unavailable");expect(closed).toBe(1);expect(contextClosed).toBe(0);const events=read(path,"utf8").trim().split("\n").map(JSON.parse);expect(events.map(x=>x.kind)).toEqual(["host","protective-close","browser-close-requested","browser-close"])}finally{rmSync(dir,{recursive:true,force:true})}
});

test("owned process rows agree with independent SQLite recursive ancestry",()=>{
 const fixture=JSON.parse(readFileSync(new URL("./bim-process-fixture.json",import.meta.url),"utf8"));
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-process-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 const rows=processRowsV1(fixture.rows,fixture.root,pid=>pid*1000);expect(rows.map(row=>row.pid).sort((a,b)=>a-b)).toEqual(fixture.expected);expect(expected).toEqual(fixture.expected);expect(rows.find(row=>row.pid===13).footprintBytes).toBe(13000);expect(processRowsV1(fixture.rows,99,()=>0)).toEqual([]);
});

test("unresponsive browser close triggers bounded context fallback",async()=>{
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl"),root=new EventEmitter();root.detach=async()=>{};let fallback=0;
 const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{fallback++}})});
 try{await expect(startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:()=>new Promise(()=>{})},page,readState:()=>null,logPath:path,closeTimeoutMs:10})).rejects.toThrow("unavailable");expect(fallback).toBe(1);const events=read(path,"utf8").trim().split("\n").map(JSON.parse);expect(events.find(x=>x.kind==="browser-close").status).toBe("timeout");expect(events.find(x=>x.kind==="context-close").status).toBe("closed")}finally{rmSync(dir,{recursive:true,force:true})}
});

test("browser close refusal and timeout fallback agree with SQLite fixture",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("./bim-close-fixture.json",import.meta.url),"utf8"));const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-close-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const row of fixture.cases){const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl"),root=new EventEmitter();root.detach=async()=>{};let fallback=0;const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{fallback++}})});const close=()=>row.browser==="closed"?Promise.resolve():row.browser==="failed"?Promise.reject(new Error("refused")):new Promise(()=>{});
 try{await expect(startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close},page,readState:()=>null,logPath:path,closeTimeoutMs:10})).rejects.toThrow("unavailable");expect(fallback>0).toBe(expected[row.browser]);expect(expected[row.browser]).toBe(row.expectedFallback);const events=read(path,"utf8").trim().split("\n").map(JSON.parse);expect(events.find(x=>x.kind==="browser-close").status).toBe(row.browser)}finally{rmSync(dir,{recursive:true,force:true})}}
});

test("guard abort races stalled download and preserves successful download",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("./bim-abort-fixture.json",import.meta.url),"utf8"));const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-abort-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const row of fixture.cases){const work=new Promise(resolve=>setTimeout(()=>resolve("download"),row.downloadMs));const signal=row.stopMs===null?undefined:new Promise(resolve=>setTimeout(()=>resolve("pressure"),row.stopMs));let outcome;try{outcome=await waitForGbxmlResultV1(work,signal)}catch(error){outcome=error.message.includes("pressure")?"pressure":"other"}expect(outcome,row.id).toBe(expected[row.id]);expect(outcome).toBe(row.expect)}
});

test("the real guard announces pressure before slow browser teardown",async()=>{
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl"),root=new EventEmitter();root.detach=async()=>{};root.send=async()=>({targetInfos:[]});let calls=0,fallback=0;const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{fallback++}}),evaluate:async()=>[]});const readState=()=>({atMs:Date.now(),host:{availableMegabytes:5000,pressure:++calls===1?"normal":"warn",swapOutMegabytesPerSecond:100}});
 try{const stop=await startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:()=>new Promise(()=>{})},page,readState,logPath:path,intervalMs:10,closeTimeoutMs:50});expect(await stop.stopped).toBe("pressure");expect(fallback).toBe(0);await expect(stop()).rejects.toThrow("pressure");expect(fallback).toBe(1)}finally{rmSync(dir,{recursive:true,force:true})}
});

test("optional browser growth stop measures only a unique dedicated Chrome parent", async () => {
 const { browserFootprintDecisionV1 } = await import("./bim-gbxml-guard.mjs");
 const mib=1_048_576, root=7, limit=fixture.growth.limitMiB*mib;
 const browser={pid:12,ppid:root,name:"Google Chrome for Testing",footprintBytes:fixture.growth.initialMiB*mib};
 const renderer={pid:14,ppid:12,name:"Google Chrome for Testing Helper (Renderer)",footprintBytes:3_000*mib};
 const initial=browserFootprintDecisionV1([browser,renderer],root,limit);
 expect(initial).toEqual({baseline:{pid:12,bytes:70*mib},decision:"continue"});
 const db=new Database(":memory:");
 try {
  const oracle=db.query(`SELECT CASE WHEN count(*) != 1 OR max(value) IS NULL THEN 'browser-footprint-unavailable' WHEN max(value)-?2 >= ?3 THEN 'browser-growth' ELSE 'continue' END AS decision FROM json_each(?1)`);
  for (const row of fixture.growth.cases) {
   const direct=row.direct.map((value,index)=>({...browser,pid:browser.pid+index,footprintBytes:value===null?null:value*mib}));
   expect(oracle.get(JSON.stringify(row.direct),fixture.growth.initialMiB,fixture.growth.limitMiB).decision).toBe(row.expected);
   expect(browserFootprintDecisionV1([...direct,renderer],root,limit,initial.baseline).decision).toBe(row.expected);
  }
  expect(browserFootprintDecisionV1([{...browser,pid:13}],root,limit,initial.baseline).decision).toBe("browser-footprint-unavailable");
 } finally {db.close()}

});

test("growth stop closes the owned browser before host pressure", async () => {
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl");
 const root=new EventEmitter();root.detach=async()=>{};root.send=async()=>({targetInfos:[]});
 const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{}}),evaluate:async()=>[]});
 const rootPid=process.pid, chromePid=rootPid+1, rendererPid=rootPid+2, mib=1_048_576;
 const rows=[{pid:rootPid,ppid:1,name:"bun",kilobytes:7},{pid:chromePid,ppid:rootPid,name:"Google Chrome for Testing",kilobytes:7},{pid:rendererPid,ppid:chromePid,name:"Google Chrome for Testing Helper (Renderer)",kilobytes:7}];
 let readings=0,closed=0,stop;
 try {
  stop=await startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:async()=>{closed++}},page,readState:()=>({atMs:Date.now(),host:{availableMegabytes:7000,pressure:"normal",swapOutMegabytesPerSecond:0}}),logPath:path,intervalMs:20,processIntervalMs:10,browserGrowthBytes:fixture.growth.limitMiB*mib,readProcessRows:async()=>{readings++;return rows},footprint:pid=>pid===chromePid?(readings===1?70:454)*mib:800*mib});
  const decision=await Promise.race([stop.stopped,new Promise(resolve=>setTimeout(()=>resolve("late"),200))]);
  expect(decision).toBe("browser-growth");
  await expect(stop()).rejects.toThrow("browser-growth");
  expect(closed).toBe(1);
  const events=read(path,"utf8").trim().split("\n").map(JSON.parse);
  expect(events.filter(x=>x.kind==="host").every(x=>x.decision==="continue")).toBe(true);
  expect(events.find(x=>x.kind==="protective-close").reason).toBe("browser-growth");
 } finally {await stop?.().catch(()=>{});rmSync(dir,{recursive:true,force:true})}
});

test("later stage transitions survive the capped diagnostic stream", async () => {
 const dir=mkdtempSync(join(import.meta.dirname,"🗑️generated/guard-test-")),path=join(dir,"samples.jsonl"),root=new EventEmitter();root.detach=async()=>{};root.send=async()=>({targetInfos:[]});
 const page=Object.assign(new EventEmitter(),{context:()=>({close:async()=>{}}),evaluate:async()=>[]});
 try {
  const stop=await startGbxmlGuardV1({browser:{newBrowserCDPSession:async()=>root,close:async()=>{}},page,readState:()=>({atMs:Date.now(),host:{availableMegabytes:7000,pressure:"normal",swapOutMegabytesPerSecond:0}}),logPath:path,intervalMs:60000});
  const emit=text=>page.emit("console",{text:()=>text});
  for(let i=0;i<257;i++)emit("bim-export-gbxml-surfaces actor=1");
  for(const stage of ["spaces","spaces","serialize","serialize"])emit(`bim-export-gbxml-${stage} actor=1`);
  emit("[TRACE] guest linear memory turn=7 bytes=12345");
  const receipts=JSON.parse(readFileSync(new URL("./bim-gbxml-receipt-fixture.json",import.meta.url),"utf8"));
  for(const message of receipts.malformed)emit(message);
  for(const row of receipts.valid)emit(row.message);
  await stop();
  const events=read(path,"utf8").trim().split("\n").map(JSON.parse), progress=events.filter(x=>x.kind==="actor-progress");
  expect(progress.length).toBe(258);
  const database=new Database(":memory:");
  const parse=database.query("select substr(value,1+instr(value,'=')) as value from json_each(?)");
  const expected=receipts.valid.slice(0,receipts.maxRecords).map(({message,receipt})=>{
   const fields=message.slice(message.indexOf("axis=")).split(" ");
   const values=parse.all(JSON.stringify(fields)).map(row=>row.value);
   expect(values).toEqual(Object.values(receipt));
   return receipt;
  });
  database.close();
  expect(events.filter(row=>row.kind==="lifecycle-receipt-mismatch").map(({axis,whole,before,after,site})=>({axis,whole,before,after,site}))).toEqual(expected);
  expect(progress.slice(-2).map(x=>x.message)).toEqual(["bim-export-gbxml-spaces actor=1","bim-export-gbxml-serialize actor=1"]);
  expect(events.find(x=>x.kind==="export-stop").stage).toBe("bim-export-gbxml-serialize");
 } finally {rmSync(dir,{recursive:true,force:true})}
});

test("gbXML download stops on a terminal actor refusal and detaches its listener",async()=>{
 const sql=new Database(":memory:");
 const isTerminal=sql.query("select ?='error' and (? like 'undeclared refusal actor.poll.failed: original-turn.native-return-refused:%' or ? like 'typed-operation progress refresh failed Error: actor-poll.terminal%') as value");
 for(const row of fixture.actorTerminal){
  expect(Boolean(isTerminal.get(row.level,row.text,row.text).value)).toBe(row.terminal);
  const page=new EventEmitter(), watch=watchGbxmlActorTerminalV1(page);
  try{
   const pending=waitForGbxmlResultV1(row.terminal?new Promise(()=>{}):Promise.resolve("download"),undefined,watch.failed);
   page.emit("console",{type:()=>row.level,text:()=>row.text});
   if(row.terminal)await expect(pending).rejects.toThrow(row.text.split("\n")[0]);
   else expect(await pending).toBe("download");
  }finally{watch.dispose();}
  expect(page.listenerCount("console")).toBe(0);
 }
 sql.close();
});
