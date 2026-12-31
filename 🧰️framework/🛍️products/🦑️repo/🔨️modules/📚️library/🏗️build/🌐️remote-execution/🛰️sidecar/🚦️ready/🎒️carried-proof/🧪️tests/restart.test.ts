/** 🔁️ Contract: a restarted readiness role stays ready on what its predecessor proved, for a bounded time and for the same installed generation, and lets its own evidence replace it.
 * @see ../🟦️.ts @see ../../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createReadyLeaseV1,createReadyPortsV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,READY_STATUS_SCHEMA_V1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStageV1,type ReadyStatusV1} from "../../🟦️.ts";
import {nativeRepoLayoutV1} from "../../../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temporary=(prefix:string):string=>{const path=mkdtempSync(join(tmpdir(),prefix));scratch.push(path);return path;};
const GENERATION="a".repeat(64),OTHER="b".repeat(64),NOW=10_000_000_000,MINUTE=60_000;
const ALL=schema.definitions.DegradedPolicy.const.capabilities;
const OK={repo:null,toolchain:null,dependencies:null,workspace:null};
const BROKEN={...OK,dependencies:"bun -e: error: Cannot find package 'typescript'"};
const HOLD={stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"};
const proofOf=(input:Readonly<{atMs:number;generation?:string;probes?:Record<string,string|null>}>)=>({version:1 as const,published:{atMs:input.atMs,generation:input.generation??GENERATION,digest:"c".repeat(64),readyMs:1,degraded:null},round:{atMs:input.atMs,generation:input.generation??GENERATION,probes:input.probes??OK}});

async function restarted(input:Readonly<{proof:unknown;hold?:boolean;offered?:readonly string[];own?():Record<string,string|null>|undefined;round?():unknown;sleeps?:number}>){
 const shared:{now:number;state:ReadyLocalStateV1;proof:any}={now:NOW,state:emptyReadyStateV1(),proof:input.proof},controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[];
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)});
 shared.state={...emptyReadyStateV1(),readyMs:1,stages:Object.fromEntries(digest.stages.filter(row=>input.hold===false||row.name!=="native").map(row=>[row.name,{digest:row.digest,doneMs:NOW-1,generation:GENERATION}]))};
 let sleeps=0;
 const ports={
  server:false,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds:number)=>{shared.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,1));if(++sleeps>=(input.sleeps??3))controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:(state:ReadyLocalStateV1)=>{shared.state=structuredClone(state);}},
  proof:{read:()=>structuredClone(shared.proof),write:(proof:unknown)=>{shared.proof=structuredClone(proof);}},
  marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,human:()=>false,generation:()=>GENERATION,
  lease:createReadyLeaseV1({directory:temporary("ready-carried-"),owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async()=>({exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:shared.now,peakMegabytes:1,tail:[]}),
  holds:()=>input.hold===false?[]:[HOLD],
  probes:input.own??(()=>undefined),probeRound:input.round??(()=>undefined),offered:()=>input.offered??[],
  status:{update:(patch:Partial<ReadyStatusV1>)=>{updates.push(patch);}},say:()=>{},
 } as unknown as ReadyPortsV1;
 await runReadyV1(ports,controller.signal);
 return{updates,shared};
}
const withheld=(updates:readonly Partial<ReadyStatusV1>[])=>updates.map(update=>[update.ready,update.degraded?.capabilitiesWithheld]);

test("a held worker that was restarted twice serves what the young proof proved",async()=>{
 const{updates,shared}=await restarted({proof:proofOf({atMs:NOW-MINUTE})});
 expect(updates.length).toBeGreaterThan(0);
 for(const row of withheld(updates))expect(row).toEqual([true,[]]);
 expect(shared.proof).toEqual(proofOf({atMs:NOW-MINUTE}));
});

test("a probe that failed stays failed, whatever was offered",async()=>{
 const{updates}=await restarted({proof:proofOf({atMs:NOW-MINUTE,probes:BROKEN}),offered:["test"]});
 for(const row of withheld(updates))expect(row).toEqual([true,["graph","typecheck","test","run"]]);
});

for(const [name,proof] of [["too old",proofOf({atMs:NOW-31*MINUTE})],["of another generation",proofOf({atMs:NOW-MINUTE,generation:OTHER})],["missing",null]] as const)
test(`a proof ${name} withholds as before and is revoked`,async()=>{
 const{updates,shared}=await restarted({proof});
 expect(updates.length).toBeGreaterThan(0);
 for(const row of withheld(updates))expect(row).toEqual([false,ALL]);
 expect(shared.proof?.published??null).toBeNull();
});

test("an own first round that takes longer than the limit is not covered beyond it",async()=>{
 const{updates,shared}=await restarted({proof:proofOf({atMs:NOW-20*MINUTE}),sleeps:60});
 expect(shared.now-NOW).toBeGreaterThan(10*MINUTE);
 expect(withheld(updates)[0]).toEqual([true,[]]);
 expect(withheld(updates).at(-1)).toEqual([false,ALL]);
 expect(shared.proof.published).toBeNull();
});

test("a capability whose own probe passed serves while the others are still unanswered",async()=>{
 let calls=0;
 const{updates}=await restarted({proof:null,own:()=>calls++?{repo:null}:undefined});
 expect(withheld(updates)[0]).toEqual([false,ALL]);
 expect(withheld(updates).at(-1)).toEqual([true,ALL.filter(name=>!["doctor","leases","cache","clean"].includes(name))]);
});

test("the own round replaces the carried one and is recorded",async()=>{
 const own={...OK,workspace:"cargo metadata: broken"},round={atMs:NOW,generation:GENERATION,probes:own};
 const{updates,shared}=await restarted({proof:proofOf({atMs:NOW-MINUTE}),own:()=>own,round:()=>round});
 for(const row of withheld(updates))expect(row).toEqual([true,["cargo"]]);
 expect(shared.proof.round).toEqual(round);
 expect(shared.proof.published).toMatchObject({atMs:NOW,generation:GENERATION,degraded:{capabilitiesWithheld:["cargo"]}});
});

test("a worker without a hold records what it publishes on its own evidence",async()=>{
 const{shared}=await restarted({proof:null,hold:false});
 expect(shared.proof.published).toMatchObject({generation:GENERATION,degraded:null});
 expect(shared.proof.published.atMs).toBeGreaterThanOrEqual(NOW);
});

async function firstStatus(proof:unknown){
 const root=temporary("ready-first-"),fleet=temporary("ready-first-fleet-"),environment={SEMIO_FLEET_STORE_ROOT:fleet,LOCALAPPDATA:join(root,"AppData","Local")};
 const current=join(nativeRepoLayoutV1(process.platform,root,environment.LOCALAPPDATA).root,"current.json"),install=(generation:string):void=>{mkdirSync(dirname(current),{recursive:true});writeFileSync(current,JSON.stringify({generation}));};
 install(GENERATION);
 const state=join(root,".cache","f","ready","state.json");mkdirSync(dirname(state),{recursive:true});writeFileSync(state,JSON.stringify({...emptyReadyStateV1(),proof}));
 const stage:ReadyStageV1={name:"dependencies",kind:"repo",arguments:["--help"],timeoutMilliseconds:1000,inputs:["package.json"],bootstrapInput:false},written:ReadyStatusV1[]=[];
 const ports=await createReadyPortsV1({root,home:root,environment,origin:"fixture",group:undefined,stages:[stage],say:()=>{},writer:{write:(file,text)=>{if(file.endsWith("ready.json"))written.push(JSON.parse(text));},flush:async()=>undefined,pending:()=>0}});
 return{ports,written,install,beat:()=>{ports.status.heartbeat!();return written.at(-1);}};
}
const valid=new Ajv({strict:false}).compile({...READY_STATUS_SCHEMA_V1,definitions:schema.definitions});

test("the first status of a restarted worker is ready while the record of its predecessor holds",async()=>{
 const proof=proofOf({atMs:Date.now()-MINUTE}),world=await firstStatus(proof),first=world.beat()!;
 expect(first).toMatchObject({state:"ready",ready:true,pid:process.pid,digest:"c".repeat(64),readyMs:1,degraded:null,generation:GENERATION});
 expect(valid(first),JSON.stringify(valid.errors)).toBe(true);
 world.install(OTHER);
 expect(world.beat()).toMatchObject({state:"waiting",ready:false,generation:OTHER});
});

test("the first status without a holding record is not ready, as before",async()=>{
 for(const proof of [undefined,proofOf({atMs:Date.now()-31*MINUTE}),proofOf({atMs:Date.now(),generation:OTHER}),{version:1,published:{atMs:Date.now()},round:null}]){
  const world=await firstStatus(proof);
  expect(world.beat()).toMatchObject({state:"waiting",ready:false,digest:"0".repeat(64)});
 }
});

test("writing the stage state keeps the proof",async()=>{
 const proof=proofOf({atMs:Date.now()}),{ports}=await firstStatus(proof);
 ports.state.write({...emptyReadyStateV1(),attempts:2});
 expect((ports as unknown as {proof:{read():unknown}}).proof.read()).toEqual(proof);
});
