/** 🪞️ Contract: a graph read on a frozen source snapshot whose worker ends because a module is missing that the live tree has (a peer's multi-file edit landed after the capture) is no failure of the read: the pool does not restart the worker on the same snapshot, it ends the read as the typed `snapshot-stale` refusal naming the importing file and the module, and the client waits a settle, updates the snapshot, says so in English and German and reads again, bounded and cancellable. Only a module that is still missing on the live tree after the replica has settled is refused for good, with the paths of the checkout. Equal to an independent Python implementation of the parser.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs */
import{afterEach,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{createSlicePoolV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import{missingModuleOfV1,missingUnderV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs";
import{PlanRefusedErrorV1,refreshStaleSnapshotV1}from"../../🚪️client/🛰️plan/🟨️.mjs";
import{HOST_POLICY_V1,renderBothV1}from"../../📨️protocol/🎚️policy/🟨️.mjs";
import{snapshotRefreshV1,snapshotRefresherSetV1}from"../../../📸️snapshot/📌️read/🟦️.ts";
import corpus from"./🔣️.json" with {type:"json"};

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number};
const directories:string[]=[];
afterEach(()=>{for(const directory of directories.splice(0))rmSync(directory,{recursive:true,force:true});});
const digest="sha256:"+"0".repeat(64);

test("the parser equals the independent implementation on every cause and reads only a module of a file",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 for(const row of corpus.causes)expect(missingModuleOfV1(row.text),row.text).toEqual(row.parsed===null?undefined:row.parsed);
});

test("a missing module is seen on the live tree through the snapshot folder, and only below it",()=>{
 const missing=missingModuleOfV1(corpus.causes[0]!.text)!;
 expect(missingUnderV1(missing,"/s/repo-1","/w")).toMatchObject({importer:"/w/🌡️host-capacity/🎫️gate/🟦️.ts",target:"/w/🌡️host-capacity/🛤️lanes/🚪️admission/🟦️.ts"});
 expect(missingUnderV1(missing,"/s/repo-2","/w")).toBeUndefined();
});

for(const scenario of corpus.scenarios)test(scenario.name,async()=>{
 const live=mkdtempSync(join(tmpdir(),"live-")),frozen=mkdtempSync(join(tmpdir(),"frozen-"));directories.push(live,frozen);
 for(const root of[live,frozen]){mkdirSync(join(root,"🎫️gate"),{recursive:true});writeFileSync(join(root,"🎫️gate","🟦️.ts"),'import "../🚪️admission/🟦️.ts";\n');}
 const target=join(live,"🚪️admission","🟦️.ts"),land=()=>{mkdirSync(join(live,"🚪️admission"),{recursive:true});writeFileSync(target,"export {};\n");};
 if(scenario.landsAfterTicks===0)land();
 const cause=`error: Cannot find module '../🚪️admission/🟦️.ts' from '${join(frozen,"🎫️gate","🟦️.ts")}'`,started:number[]=[],progress:any[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,heartbeatMilliseconds:corpus.tickMilliseconds/3,
  restartPolicy:{backoffMilliseconds:[1],settleMilliseconds:60000,progressMilliseconds:60,totalMaximum:100,sameCauseMaximum:3},
  quietPolicy:{milliseconds:corpus.quietMilliseconds,maximumMilliseconds:60000,totalMaximumMilliseconds:60000,floorMilliseconds:1},
  lastChange:()=>({at:"2026-12-03T10:00:00.000Z"}),hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>{const listeners:Record<string,(value:unknown)=>void>={};started.push(started.length+1);queueMicrotask(()=>listeners.exit?.(75));return{pid:undefined,stderrTail:()=>cause,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};}});
 const lands=scenario.landsAfterTicks===null||scenario.landsAfterTicks===0?undefined:setTimeout(land,scenario.landsAfterTicks*corpus.tickMilliseconds);
 const began=Date.now(),outcome=await pool.run({root:live,snapshot:{digest,root:frozen}},{onProgress:(_ms:number,detail:any)=>progress.push(detail)}).then(()=>({}) as any,reason=>({error:reason}) as any);
 clearTimeout(lands);await pool.close();
 expect(started.length,"the worker is not started again on the same snapshot").toBe(scenario.starts);
 const fields=outcome.error.fields;
 for(const language of["en","de"] as const){
  const text=renderBothV1(scenario.outcome==="stale"?"host-slice-snapshot-stale":outcome.error.key,fields)[language];
  expect(text).toContain(join("🎫️gate","🟦️.ts"));expect(text).toContain(join("🚪️admission","🟦️.ts"));expect(text).not.toContain(frozen);expect(text).not.toMatch(/\{[a-z]+\}/u);
 }
 if(scenario.outcome==="stale"){
  expect(outcome.error.code).toBe("slice-snapshot-stale");
  if(scenario.landsAfterTicks===0)expect(Date.now()-began,"nothing to wait for").toBeLessThan(corpus.quietMilliseconds);
 }else{
  expect(outcome.error.code).toBe("slice-import-missing");
  expect(Date.now()-began,"it waited for the replica to settle before refusing").toBeGreaterThanOrEqual(corpus.quietMilliseconds*0.8);
 }
},30_000);

test("a Node loader message with a path longer than the usual cause limit is waited for on the live tree, not restarted three times",async()=>{
 const live=mkdtempSync(join(tmpdir(),"live-"));directories.push(live);
 const deep=join(live,...Array.from({length:6},(_,index)=>"📥️load-"+String(index).repeat(40)+"💾️"));mkdirSync(deep,{recursive:true});
 const importer=join(deep,"🟦️.ts"),cause=`Error [ERR_MODULE_NOT_FOUND]: Cannot find module '${join(deep,"🚪️admission","🟨️.mjs")}' imported from ${importer}`;
 expect(cause.length).toBeGreaterThan(300);writeFileSync(importer,'import "./🚪️admission/🟨️.mjs";\n');
 const started:number[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,heartbeatMilliseconds:corpus.tickMilliseconds/3,
  restartPolicy:{backoffMilliseconds:[1],settleMilliseconds:60000,progressMilliseconds:60,totalMaximum:100,sameCauseMaximum:3},
  quietPolicy:{milliseconds:corpus.quietMilliseconds,maximumMilliseconds:60000,totalMaximumMilliseconds:60000,floorMilliseconds:1},
  lastChange:()=>({at:"2026-12-03T10:00:00.000Z"}),hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>{const listeners:Record<string,(value:unknown)=>void>={};started.push(started.length+1);queueMicrotask(()=>listeners.exit?.(75));return{pid:undefined,stderrTail:()=>cause,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};}});
 const began=Date.now(),outcome=await pool.run({root:live},{onProgress:()=>undefined}).then(()=>({}) as any,reason=>({error:reason}) as any);
 await pool.close();
 expect(outcome.error.code,"the pool waited for the replica instead of counting three identical failures").toBe("slice-import-missing");
 expect(outcome.error.importer).toBe(importer);expect(started.length).toBe(1);
 expect(Date.now()-began).toBeGreaterThanOrEqual(corpus.quietMilliseconds*0.8);
},30_000);

const staleRefusal=()=>new PlanRefusedErrorV1({t:"refused",code:"snapshot-stale",retry:"later",fields:{importer:"🎫️gate/🟦️.ts",missing:"🚪️admission/🟦️.ts"},message:renderBothV1("host-slice-snapshot-stale",{importer:"🎫️gate/🟦️.ts",missing:"🚪️admission/🟦️.ts"})});

test("the client says which module in both languages, waits the settle, updates the snapshot and returns it",async()=>{
 const lines:any[]=[],began=Date.now();
 const next=await refreshStaleSnapshotV1({error:staleRefusal(),count:2,refresh:async()=>({digest:"sha256:"+"1".repeat(64),root:"/s/repo-1"}),onProgress:line=>lines.push(line),policy:{maximum:3,settleMilliseconds:corpus.refresh.settleMilliseconds}});
 expect(next).toEqual({digest:"sha256:"+"1".repeat(64),root:"/s/repo-1"});
 expect(Date.now()-began,"the settle grows with the number of the update").toBeGreaterThanOrEqual(corpus.refresh.settleMilliseconds*2*0.8);
 for(const language of["en","de"] as const){expect(lines[0].message[language]).toContain("🚪️admission/🟦️.ts");expect(lines[0].message[language]).toContain("2");expect(lines[0].message[language]).toContain("3");expect(lines[1].message[language]).toContain("sha256:1111");}
});

test("the client refuses with the original refusal when no snapshot can be updated, and the settle is cancellable",async()=>{
 const error=staleRefusal();
 await expect(refreshStaleSnapshotV1({error,count:1,refresh:async()=>undefined,onProgress:()=>undefined,policy:{maximum:3,settleMilliseconds:1}})).rejects.toBe(error);
 const controller=new AbortController(),waiting=refreshStaleSnapshotV1({error,count:1,refresh:async()=>({digest,root:"/s"}),onProgress:()=>undefined,signal:controller.signal,policy:{maximum:3,settleMilliseconds:60_000}});
 setTimeout(()=>controller.abort(new Error("cancelled")),20);
 await expect(waiting).rejects.toThrow("cancelled");
});

test("the update is the one the holder of the snapshot registered, and nothing without a snapshot",async()=>{
 const environment={SEMIO_SOURCE_SNAPSHOT_RECEIPT:"/r/receipt.json"};
 expect(await snapshotRefreshV1({})).toBeUndefined();expect(await snapshotRefreshV1(environment)).toBeUndefined();
 snapshotRefresherSetV1("/r/receipt.json",async()=>({digest,root:"/s"}));
 expect(await snapshotRefreshV1(environment)).toEqual({digest,root:"/s"});
 snapshotRefresherSetV1("/r/receipt.json",undefined);
 expect(await snapshotRefreshV1(environment)).toBeUndefined();
});
