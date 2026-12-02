/** 🔌️ Contract: every consumer of the shared fleet store asks `storeGateV1` before a synchronous touch, so a volume whose opens are held (macOS waits for a consent prompt for network volumes), that does not answer or is gone is skipped at once and the reason is typed and given in English and German; a gate that ended `ok` lets the touch through.
 * @see ./🧫️fixtures/🔣️.json the cases
 * @see ./🐍️.py the independent oracle */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {claimDirectoriesV1,appendClaimEventV1,readClaimEventsV1,type ClaimEventV1} from "../../🏷️file-claims/🟦️.ts";
import {createStoreGateV1,requireStoreOpenV1,STORE_GATE_POLICY_V1,type StoreGateV1} from "../🟦️.ts";
import {probeStoreAccessV1,storeAccessWorkerSourceV1,type StoreAccessV1} from "../🔌️probe/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const workers:Record<string,string>={normal:storeAccessWorkerSourceV1,"blocks-after-stat":"self.onmessage=()=>{self.postMessage(\"statted\");};","blocks-at-stat":"self.onmessage=()=>{};"};
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the policy of the gate is the authored one",()=>{
 expect(STORE_GATE_POLICY_V1.probeDeadlineMilliseconds).toBeGreaterThan(0);
 expect(STORE_GATE_POLICY_V1.renewShare).toBeLessThan(1);
});

const gateOf=(row:typeof fixture.cases[number]):StoreGateV1=>createStoreGateV1({probe:(root,deadline)=>probeStoreAccessV1(root,deadline,workers[row.worker]),policy:{...STORE_GATE_POLICY_V1,probeDeadlineMilliseconds:fixture.probeDeadlineMilliseconds}});

for(const row of fixture.cases)test(`${row.name}: the gate ends as ${row.access} within the limit and every consumer ${row.access==="ok"?"reads the store":"skips it"}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-"));scratch.push(directory);
 const store=row.root==="directory"?directory:join(directory,"none"),started=Date.now(),gate=gateOf(row);
 if(row.root==="directory"){mkdirSync(join(directory,"v1","origins","m1","claims"),{recursive:true});appendClaimEventV1(join(directory,"v1","origins","m1","claims"),{version:1,id:"00000001",kind:"claimed",agent:"other",path:"a.ts",atMs:Date.now()} satisfies ClaimEventV1);}
 expect(gate.open(store)).toBe(false);
 expect(gate.skip(store)?.access).toBe("unknown");
 expect(await gate.settle(store)).toBe(row.access as never);
 expect(Date.now()-started).toBeLessThan(fixture.limitMilliseconds);
 expect(gate.open(store)).toBe(row.access==="ok");
 const text=gate.text(store),skip=gate.skip(store);
 expect(text!==undefined).toBe(row.text);
 expect(skip===undefined).toBe(row.access==="ok");
 if(text!==undefined&&skip!==undefined){expect(text.en.length).toBeGreaterThan(0);expect(text.de.length).toBeGreaterThan(0);expect(text.en).not.toBe(text.de);expect(skip.access).toBe(row.access as never);expect({en:skip.en,de:skip.de}).toEqual(text);}
 let refused:Error|undefined;try{requireStoreOpenV1(store,gate);}catch(error){refused=error as Error;}
 expect(refused===undefined).toBe(row.consumers.write==="through");
 if(refused!==undefined){expect(refused.message).toContain(text!.en);expect(refused.message).toContain(text!.de);}
});

test("a gate that is not the process gate keeps the claims of the store local and says why",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-claims-"));scratch.push(directory);
 const own=join(directory,"v1","origins","m2","claims"),other=join(directory,"v1","origins","m1","claims");
 mkdirSync(other,{recursive:true});writeFileSync(join(other,"0000000000001-other-00000001.json"),JSON.stringify({version:1,id:"00000001",kind:"claimed",agent:"other",path:"a.ts",atMs:1}));
 const before=claimDirectoriesV1({root:directory,environment:{SEMIO_FLEET_STORE_ROOT:directory},origin:"m2"});
 expect(before.read).toEqual([join(directory,".cache","f","claims")]);
 expect(before.skipped?.access).toBeDefined();
 expect(before.skipped?.en.length).toBeGreaterThan(0);
 expect(before.skipped?.de.length).toBeGreaterThan(0);
 const {storeGateV1}=await import("../🟦️.ts");
 expect(await storeGateV1.settle(directory)).toBe("ok");
 const after=claimDirectoriesV1({root:directory,environment:{SEMIO_FLEET_STORE_ROOT:directory},origin:"m2"});
 expect(after.skipped).toBeUndefined();
 expect(after.write).toBe(own);
 expect(after.read).toEqual([own,other]);
 expect(readClaimEventsV1(after.read).events.map(event=>event.agent)).toEqual(["other"]);
});

test("the timeline of verdicts follows the fake clock",async()=>{
 let clock=0,next:StoreAccessV1="ok",started=0;
 const gate=createStoreGateV1({probe:async()=>{started++;return next;},now:()=>clock,policy:fixture.policy});
 for(const step of fixture.timeline.steps){
  clock=step.at;if(step.probe!==undefined)next=step.probe as StoreAccessV1;
  const value=step.do==="open"?gate.open("/store"):step.do==="access"?gate.access("/store"):await gate.settle("/store");
  await Promise.resolve();await Promise.resolve();
  expect(value).toBe(step.expect as never);
  if(step.probesStarted!==undefined)expect(started).toBe(step.probesStarted);
 }
});

test("a probe that throws ends as stalled instead of rejecting",async()=>{
 const gate=createStoreGateV1({probe:async()=>{throw Error("no worker");}});
 expect(await gate.settle("/store")).toBe("stalled");
 expect(gate.open("/store")).toBe(false);
});

test("no store is never open and settles as missing",async()=>{
 const gate=createStoreGateV1({probe:async()=>"ok"});
 expect(gate.open(undefined)).toBe(false);
 expect(gate.open("")).toBe(false);
 expect(await gate.settle(undefined)).toBe("missing");
});

test("the independent oracle agrees with the language-agnostic fixture",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(run.status).toBe(0);
});
