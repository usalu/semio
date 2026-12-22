import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
setDefaultTimeout(60_000);
import {spawnSync} from "node:child_process";
import {generateKeyPairSync} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {healLoopEvidenceV1,healLoopFileV1,healLoopMemoryV1,healLoopNoticeV1,healLoopPlanV1,healLoopPolicyV1,healLoopReadV1,healLoopRestartOutcomeV1,healLoopSchemaV1,healLoopSilentStateV1,healLoopVerdictV1,healLoopWriteV1} from "../🟨️.mjs";
import {meshPolicyV1} from "../../../🕸️mesh/🟨️.mjs";
import {healRoundV1 as healRoundUnsignedV1,healStorePathsV1} from "../../🟨️.mjs";
import {meshEntrySignV1} from "../../../🕸️mesh/🧭️reach/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[],MIN=60_000;
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-loop-"));scratch.push(path);return path;};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},healLoopSchemaV1).validate(value).length===0;

test("the fixture is valid against the schema and the verdicts give its expectations",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 expect(fixture.verdict.length).toBeGreaterThanOrEqual(30);
 for(const row of fixture.verdict){
  const verdict=healLoopVerdictV1(row.input);
  expect({state:verdict.state,action:verdict.action,report:verdict.report,attempts:verdict.attempts},row.name).toEqual(row.expected);
 }
});

test("the outcome of a restart-ready answer gives the fixture: only an off readiness role in the record of the new agent holds the peer as roles-off, with its switch; the switches are those of the gate and the role-state schema, and the timeout of the call covers every wait of the gate",()=>{
 expect(fixture.restart.length).toBeGreaterThanOrEqual(8);
 for(const row of fixture.restart)expect(healLoopRestartOutcomeV1(row.detail),row.name).toEqual(row.expected);
 expect([...healLoopSchemaV1.definitions.Switch.enum].sort()).toEqual([...meshPolicyV1.restartReady.switches].sort());
 const gate=meshPolicyV1.restartReady;
 expect(healLoopPolicyV1.restartReadyTimeoutSeconds*1000).toBeGreaterThan(gate.graceMilliseconds+gate.agentWaitMilliseconds+gate.roleWaitMilliseconds+2*gate.confirmIntervalMilliseconds);
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");
 expect(run.status).toBe(0);
});

test("every state has an English and a German notice without an open parameter, silent ones name the last heard age",()=>{
 const states=Object.keys(healLoopSchemaV1.definitions.Messages.const).map(key=>key.replace("heal.loop-",""));
 expect(states.sort()).toEqual(healLoopSchemaV1.definitions.State.enum.filter((state:string)=>state!=="ok").sort());
 for(const state of states){
  const notice=healLoopNoticeV1(state,{peer:"g1-m08",minutes:12,heard:268,attempts:2,hold:360,reason:"exit 70",intent:"unmarked",switch:"SEMIO_READY"});
  expect(notice.en).not.toMatch(/\{[a-z]+\}/u);expect(notice.de).not.toMatch(/\{[a-z]+\}/u);
  if(state.startsWith("silent-")&&state!=="silent-unknown"){expect(notice.en).toContain("268");expect(notice.de).toContain("268");}
 }
 expect(healLoopNoticeV1("silent-gate-down",{peer:"g1-m08",heard:268}).en).not.toMatch(/expired/u);
});

test("the silent state follows the failure of the connection",()=>{
 expect(healLoopSilentStateV1(false,"ssh: connect to host 10.0.0.1 port 22977: Connection refused")).toBe("silent-gate-down");
 expect(healLoopSilentStateV1(false,"ssh: connect to host 10.0.0.1 port 22977: Operation timed out")).toBe("silent-host-off");
 expect(healLoopSilentStateV1(false,"ssh: connect to host x: No route to host")).toBe("silent-host-off");
 expect(healLoopSilentStateV1(true,"Connection refused")).toBe("silent-unmeshed");
 expect(healLoopSilentStateV1(false,undefined)).toBe("silent-unknown");
});

test("the memory counts attempts, restarts the window after it ran out and holds a state across reports",()=>{
 const now=1_800_000_000_000,first=healLoopMemoryV1(null,{peer:"g1-m01",healer:"g1-m02",state:"loop-stopped",nowMs:now,event:"attempt"});
 expect(first).toMatchObject({attempts:1,firstAttemptMs:now,lastAttemptMs:now,reportedMs:null,sinceMs:now});
 expect(validate("Memory",first)).toBe(true);
 const second=healLoopMemoryV1(first,{peer:"g1-m01",healer:"g1-m02",state:"loop-stopped",nowMs:now+40*MIN,event:"attempt"});
 expect(second).toMatchObject({attempts:2,firstAttemptMs:now,lastAttemptMs:now+40*MIN,sinceMs:now});
 const off=healLoopMemoryV1(second,{peer:"g1-m01",healer:"g1-m02",state:"roles-off",nowMs:now+41*MIN,event:"roles-off",switch:"SEMIO_OWNER_POOL"});
 expect(off).toMatchObject({state:"roles-off",attempts:2,reportedMs:now+41*MIN,sinceMs:now+41*MIN,switch:"SEMIO_OWNER_POOL"});
 expect(validate("Memory",off)).toBe(true);
 const reported=healLoopMemoryV1(off,{peer:"g1-m01",healer:"g1-m02",state:"roles-off",nowMs:now+25*60*MIN,event:"report"});
 expect(reported.switch,"a later report keeps the switch").toBe("SEMIO_OWNER_POOL");
 expect(validate("Memory",{...off,switch:"SEMIO_OTHER"})).toBe(false);
 const held=healLoopVerdictV1({nowMs:now+42*MIN,retired:false,reachable:true,unmeshed:false,failure:null,status:{replicaPid:1,boot:{state:{phase:"running",startedAgeMs:healLoopPolicyV1.recordExpireMilliseconds}}},readyAgeMs:healLoopPolicyV1.recordExpireMilliseconds,beatAgeMs:0,lastHeardMs:0,memory:off});
 expect(held).toMatchObject({state:"roles-off",action:"operator",params:{switch:"SEMIO_OWNER_POOL"}});
 const later=healLoopMemoryV1(second,{peer:"g1-m01",healer:"g1-m02",state:"loop-stopped",nowMs:now+7*60*MIN,event:"attempt"});
 expect(later).toMatchObject({attempts:1,firstAttemptMs:now+7*60*MIN});
});

test("the evidence reads the age of the record by the clock of the machine and the last sign of life of a silent one",()=>{
 const store=temporary(),now=1_800_000_000_000,folder=join(store,"v1","origins","g1-m08");
 mkdirSync(folder,{recursive:true});
 writeFileSync(join(folder,"ready.json"),JSON.stringify({updatedMs:now-500*MIN}));
 writeFileSync(join(folder,"attest.json"),JSON.stringify({wallMs:now-268*MIN}));
 writeFileSync(join(folder,"activity.json"),JSON.stringify({wallMs:now-270*MIN}));
 const evidence=healLoopEvidenceV1(store,"g1-m08",now);
 expect(evidence).toEqual({readyAgeMs:500*MIN,beatAgeMs:268*MIN,lastHeardMs:expect.any(Number)});
 expect(evidence.lastHeardMs).toBeGreaterThanOrEqual(0);
 expect(healLoopEvidenceV1(store,"g1-m08",now,now+10*MIN).readyAgeMs).toBe(510*MIN);
 expect(healLoopEvidenceV1(store,"g1-m99",now)).toEqual({readyAgeMs:null,beatAgeMs:null,lastHeardMs:null});
});

test("the memory file round-trips, is private to its peer and goes away on null",()=>{
 const store=temporary(),record=healLoopMemoryV1(null,{peer:"g1-m01",healer:"g1-m02",state:"loop-stopped",nowMs:1_800_000_000_000,event:"attempt"});
 healLoopWriteV1(store,"g1-m01",record);
 expect(healLoopReadV1(store,"g1-m01")).toEqual(record);
 expect(healLoopReadV1(store,"g1-m02")).toBeNull();
 healLoopWriteV1(store,"g1-m01",null);
 expect(existsSync(healLoopFileV1(store,"g1-m01"))).toBe(false);
 expect(healLoopReadV1(store,"g1-m01")).toBeNull();
});

test("the plan gives restarts within the budget, one action per peer, and a due operator report at no cost",()=>{
 const now=1_800_000_000_000,live={readyAgeMs:64*60*MIN,beatAgeMs:1000,lastHeardMs:1000},status={replicaPid:7,boot:{state:{phase:"running",ageMs:100,startedAgeMs:9_000_000,reason:""}}};
 const target=(origin:string,changes:Record<string,unknown>={})=>({origin,retired:false,reachable:true,error:null,status,evidence:live,memory:null,...changes});
 const plan=healLoopPlanV1({nowMs:now,targets:[target("g1-m01"),target("g1-m04"),target("g1-m03"),target("g1-m08",{reachable:false,status:null,error:"Connection refused",evidence:{...live,lastHeardMs:268*MIN}})],unmeshed:[{originId:"g1-m12",evidence:{readyAgeMs:null,beatAgeMs:null,lastHeardMs:297*MIN},memory:null}],busy:["g1-m03"],budget:1});
 expect(plan.map(step=>`${step.peer} ${step.action} ${step.state}`)).toEqual(["g1-m01 restart-ready loop-stopped","g1-m08 operator silent-gate-down","g1-m12 operator silent-unmeshed"]);
 expect(plan[2].notice.en).toContain("297");
});

const originKeys:Record<string,string>={},identities=new Map<string,string>();
const entry=(originId:string,changes:Record<string,unknown>={})=>{
 if(!identities.has(originId)){const pair=generateKeyPairSync("ed25519");originKeys[originId]=pair.publicKey.export({format:"der",type:"spki"}).toString("base64url");identities.set(originId,pair.privateKey.export({format:"der",type:"pkcs8"}).toString("base64url"));}
 const body={version:1,originId,platform:"macos",user:"u",port:22977,addresses:["10.0.0.9"],macs:[],userKeys:[],hostKeys:[],sequence:1,wallMs:Date.now(),...changes};
 return {...body,signature:meshEntrySignV1(body,identities.get(originId)!)};
};

test("a round restarts the dead loop of a live replica through the mesh, publishes each restart, bounds the attempts and never retries a machine whose roles are off",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=(name:string)=>join(store,"v1","origins",name);
 for(const name of ["g1-m01","g1-m04"]){
  mkdirSync(origin(name),{recursive:true});
  writeFileSync(join(origin(name),"attest.json"),JSON.stringify({wallMs:now-10_000,daemonDigest:""}));
  writeFileSync(join(origin(name),"ready.json"),JSON.stringify({updatedMs:now-64*60*60_000}));
 }
 const calls:string[]=[];
 const status=(origin:string)=>({status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:56,replicaPid:2205,stopped:[],zombies:[],boot:{state:{phase:"running",ageMs:100,startedAgeMs:9_000_000,reason:""}}}}});
 const call=async(input:{peer:{originId:string};verb:string;args:string[];timeoutSeconds?:number})=>{
  calls.push(`${input.peer.originId} ${input.verb}`);
  if(input.verb==="status")return status(input.peer.originId);
  return {status:0,answer:{ok:true,result:{before:1,after:2,ended:[1],recordAgeMs:64*60*60_000,restarted:true,...input.peer.originId==="g1-m04"?{readyState:"failed",switch:null,failure:"Cannot find module x"}:{readyState:"off",switch:"SEMIO_OWNER_POOL",failure:null}}}};
 };
 const roster=[entry("g1-server"),entry("g1-m01"),entry("g1-m04")],round=(nowMs:number)=>{for(const name of ["g1-m01","g1-m04"])writeFileSync(join(origin(name),"attest.json"),JSON.stringify({wallMs:nowMs-10_000,daemonDigest:""}));return healRoundUnsignedV1({originKeys,storeRoot:store,self:"g1-server",directory,roster,revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs});};
 const first=await round(now);
 expect(calls.filter(line=>line.endsWith("restart-ready")).sort()).toEqual(["g1-m01 restart-ready","g1-m04 restart-ready"]);
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m01 restart-ready started","g1-m01 operator refused","g1-m01 restart-ready done","g1-m04 restart-ready started","g1-m04 restart-ready done"]);
 expect(first.rows[0].notice.en).toContain("readiness");expect(first.rows[0].notice.de.length).toBeGreaterThan(0);
 const operator=first.rows[1];
 expect(operator.detail).toMatchObject({state:"roles-off",operatorOnly:true});expect(operator.notice.en).toContain("SEMIO_OWNER_POOL=off");expect(operator.notice.de).toContain("SEMIO_OWNER_POOL=off");
 expect(readFileSync(healStorePathsV1(store).audit("g1-server"),"utf8")).toContain("restart-ready");
 expect(healLoopReadV1(store,"g1-m01")).toMatchObject({state:"roles-off",attempts:1,switch:"SEMIO_OWNER_POOL"});
 expect(healLoopReadV1(store,"g1-m04")).toMatchObject({state:"loop-stopped",attempts:1});
 const before=calls.length,second=await round(now+10*MIN);
 expect(second.rows).toEqual([]);
 expect(calls.slice(before).every(line=>line.endsWith("status"))).toBe(true);
 const third=await round(now+31*MIN);
 expect(third.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m04 restart-ready started","g1-m04 restart-ready done"]);
 const fourth=await round(now+62*MIN),fifth=await round(now+93*MIN);
 expect(fourth.rows.map(row=>row.peer)).toEqual(["g1-m04","g1-m04"]);
 expect(healLoopReadV1(store,"g1-m04")).toMatchObject({attempts:3});
 expect(fifth.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m04 operator refused"]);
 expect(fifth.rows[0].notice.en).toContain("3 restarts");
 expect(calls.filter(line=>line==="g1-m01 restart-ready").length).toBe(1);
 const sixth=await round(now+124*MIN);
 expect(sixth.rows).toEqual([]);
 expect(calls.filter(line=>line==="g1-m04 restart-ready").length).toBe(3);
 const day=await round(now+25*60*MIN);
 expect(day.rows.map(row=>`${row.peer} ${row.action}`)).toEqual(["g1-m01 restart-ready","g1-m01 operator","g1-m01 restart-ready","g1-m04 restart-ready","g1-m04 restart-ready"]);
});

test("a round reports a silent machine with its last heard age and a recovered one clears its memory",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),folder=join(store,"v1","origins","g1-m08");
 mkdirSync(folder,{recursive:true});
 writeFileSync(join(folder,"attest.json"),JSON.stringify({wallMs:now-270*MIN,daemonDigest:""}));
 const down=async()=>({status:255,answer:undefined,error:"ssh: connect to host 192.168.178.88 port 22977: Connection refused"});
 const roster=[entry("g1-server"),entry("g1-m08")],round=(call:Parameters<typeof healRoundUnsignedV1>[0]["call"],nowMs:number)=>healRoundUnsignedV1({originKeys,storeRoot:store,self:"g1-server",directory,roster,revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs});
 const first=await round(down,now),row=first.rows.find(item=>item.action==="operator")!;
 expect(row.outcome).toBe("refused");
 expect(row.notice.key).toBe("heal.loop-silent-gate-down");
 expect(row.notice.en).toMatch(/27\d min/u);expect(row.notice.de).toMatch(/27\d min/u);
 expect(row.notice.en).not.toMatch(/expired/u);
 const again=await round(down,now+10*MIN);
 expect(again.rows.some(item=>item.action==="operator")).toBe(false);
 expect(healLoopReadV1(store,"g1-m08")).toMatchObject({state:"silent-gate-down"});
 const up=async()=>({status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:56,replicaPid:5,stopped:[],zombies:[],boot:{state:{phase:"running",ageMs:100,startedAgeMs:100,reason:""}}}}});
 writeFileSync(join(folder,"attest.json"),JSON.stringify({wallMs:now+10*MIN,daemonDigest:""}));
 await round(up,now+11*MIN);
 expect(healLoopReadV1(store,"g1-m08")).toBeNull();
});

test("the policy of the rule is the one the readiness watchdog and the sidecar protocol use",()=>{
 const watchdog=JSON.parse(readFileSync(join(here,"..","..","..","..","🛟️supervisor","🩺️ready-watchdog","🧬️schema","🔣️.json"),"utf8")).definitions.Policy.const;
 expect(healLoopPolicyV1.recordExpireMilliseconds).toBe(watchdog.expireMs);
 expect(healLoopPolicyV1.cooldownMilliseconds).toBe(watchdog.cooldownMs);
});

test("a round switches the synchronisation of a live replica on again, publishes it, and reports to the operator when it does not hold",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m04");
 mkdirSync(origin,{recursive:true});
 writeFileSync(join(origin,"ready.json"),JSON.stringify({updatedMs:now-9*60*60_000}));
 const calls:string[]=[];
 const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{
  calls.push(`${input.peer.originId} ${input.verb}`);
  if(input.verb==="status")return {status:0,answer:{ok:true,result:{version:1,platform:"linux",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:56,replicaPid:3941211,stopped:[],zombies:[],boot:{state:{phase:"running",ageMs:100,startedAgeMs:37_000_000,reason:""},facts:{sync:{enabled:false,intent:"temporary",ageMs:10*60*60_000}}}}}};
  return {status:0,answer:{ok:true,result:{was:"off"}}};
 };
 const roster=[entry("g1-server"),entry("g1-m04")],round=(nowMs:number)=>{writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:nowMs-10_000,daemonDigest:""}));return healRoundUnsignedV1({originKeys,storeRoot:store,self:"g1-server",directory,roster,revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs});};
 const first=await round(now);
 expect(calls.filter(line=>line.endsWith("sync-on"))).toEqual(["g1-m04 sync-on"]);
 expect(first.rows.map(row=>`${row.peer} ${row.action} ${row.outcome}`)).toEqual(["g1-m04 sync-on started","g1-m04 sync-on done"]);
 expect(first.rows[0].notice.en).toContain("synchronisation");expect(first.rows[0].notice.de).toContain("Synchronisation");
 expect(healLoopReadV1(store,"g1-m04")).toMatchObject({state:"sync-paused",attempts:1});
 expect((await round(now+10*MIN)).rows).toEqual([]);
 await round(now+40*MIN);await round(now+80*MIN);
 expect(calls.filter(line=>line==="g1-m04 sync-on").length).toBe(3);
 const operator=(await round(now+120*MIN)).rows;
 expect(operator.map(row=>`${row.action} ${row.outcome}`)).toEqual(["operator refused"]);
 expect(operator[0].detail).toMatchObject({state:"sync-ineffective",operatorOnly:true});
 expect(calls.filter(line=>line==="g1-m04 sync-on").length).toBe(3);
});

test("a sync pause that is deliberate or unmarked is never switched on by any round, and its held state is remembered for why-not-ready",async()=>{
 for(const intent of ["deliberate",null,"unknown-word"]){
  const store=temporary(),directory=temporary(),now=Date.now(),origin=join(store,"v1","origins","g1-m05");
  mkdirSync(origin,{recursive:true});
  writeFileSync(join(origin,"ready.json"),JSON.stringify({updatedMs:now-30*60*60_000}));
  const calls:string[]=[];
  const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{
   calls.push(`${input.peer.originId} ${input.verb}`);
   if(input.verb==="status")return {status:0,answer:{ok:true,result:{version:1,platform:"linux",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:56,replicaPid:3941211,stopped:[],zombies:[],boot:{state:{phase:"running",ageMs:100,startedAgeMs:37_000_000,reason:""},facts:{sync:{enabled:false,...intent===null?{}:{intent},ageMs:30*60*60_000}}}}}};
   return {status:0,answer:{ok:true,result:{was:"off"}}};
  };
  const roster=[entry("g1-server"),entry("g1-m05")],round=(nowMs:number)=>{writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:nowMs-10_000,daemonDigest:""}));return healRoundUnsignedV1({originKeys,storeRoot:store,self:"g1-server",directory,roster,revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs});};
  for(const at of [0,5,40,80,125,600])expect((await round(now+at*MIN)).rows).toEqual([]);
  expect(calls.filter(line=>!line.endsWith("status"))).toEqual([]);
  expect(healLoopReadV1(store,"g1-m05")).toMatchObject({state:"sync-held",attempts:0});
 }
});

test("a round never restarts a start that waits for the macOS consent and reports it once, and stops restarting a hung start after the policy limit with one report",async()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),origin=(name:string)=>join(store,"v1","origins",name),phases:Record<string,string>={"g1-m06":"start-hung","g1-m07":"consent-pending"};
 for(const name of Object.keys(phases))mkdirSync(origin(name),{recursive:true});
 const calls:string[]=[];
 const call=async(input:{peer:{originId:string};verb:string;args:string[]})=>{
  calls.push(`${input.peer.originId} ${input.verb}`);
  if(input.verb==="status")return {status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:now,uptimeSeconds:1,load:1,diskFreeBytes:200*1073741824,bootVersion:56,replicaPid:null,stopped:[],zombies:[],boot:{state:{phase:phases[input.peer.originId],ageMs:100,startedAgeMs:90*MIN,reason:"3 starts in a row showed no sign of life"}}}}};
  return {status:0,answer:{ok:true,result:{before:null,after:null}}};
 };
 const roster=[entry("g1-server"),entry("g1-m06"),entry("g1-m07")],round=(nowMs:number)=>{for(const name of Object.keys(phases))writeFileSync(join(origin(name),"attest.json"),JSON.stringify({wallMs:nowMs-60*MIN,daemonDigest:""}));return healRoundUnsignedV1({originKeys,storeRoot:store,self:"g1-server",directory,roster,revocations:{version:1,entries:[]},pinned:null,call,settleMs:10,nowMs});};
 const lines=async(nowMs:number)=>(await round(nowMs)).rows.map(row=>`${row.peer} ${row.action} ${row.outcome}${row.detail?.state===undefined?"":` ${row.detail.state}`}`);
 expect(await lines(now)).toEqual(["g1-m06 restart-replica started start-hung","g1-m06 restart-replica done","g1-m07 operator refused consent-pending"]);
 expect(await lines(now+10*MIN)).toEqual([]);
 expect(await lines(now+31*MIN)).toEqual(["g1-m06 restart-replica started start-hung","g1-m06 restart-replica done"]);
 const limit=await round(now+62*MIN);
 expect(limit.rows.map(row=>`${row.peer} ${row.action} ${row.outcome} ${row.detail?.state}`)).toEqual(["g1-m06 operator refused start-hang-limit"]);
 expect(limit.rows[0]!.notice.en).toContain(`${healLoopPolicyV1.maximumStartHangs} restarts`);expect(limit.rows[0]!.notice.de).toContain("hört mit den Neustarts auf");
 for(const later of [93*MIN,25*60*MIN,80*60*MIN])expect(await lines(now+later),String(later)).toEqual([]);
 expect(calls.filter(line=>line==="g1-m06 restart-replica").length).toBe(healLoopPolicyV1.maximumStartHangs);
 expect(calls.filter(line=>line.startsWith("g1-m07 ")&&!line.endsWith(" status"))).toEqual([]);
 expect(readFileSync(join(directory,"heal.jsonl"),"utf8").split("\n").filter(line=>line.includes('"escalate"'))).toEqual([]);
 expect(healLoopReadV1(store,"g1-m06")).toMatchObject({state:"start-hang-limit",attempts:2});
 expect(healLoopReadV1(store,"g1-m07")).toMatchObject({state:"consent-pending",attempts:0});
});
