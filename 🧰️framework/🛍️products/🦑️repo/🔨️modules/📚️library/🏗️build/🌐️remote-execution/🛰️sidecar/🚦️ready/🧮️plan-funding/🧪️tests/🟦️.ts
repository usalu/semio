import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{PLAN_FUNDING_POLICY_V1 as P,planCeilingMegabytesV1,readPlanPeersV1,readyPlanFundingLineV1,readyPlanFundingV1,readyPlanRefusalV1,type PlanFundingV1,type PlanPeerV1,type PlanRefusalV1}from"../🟦️.ts";
import{createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyPlanFieldsV1,readyRefusalV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1}from"../../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🧮️ Contract: a graph plan the machine could not fund (a slice load above what the broker gives, a nested plan above its command grant, a load that outgrew its grant) is classified from its evidence lines and decided against the ceiling of this machine and of the fresh peers: it waits for memory, waits for a plan of a peer that can fund it, or says that no machine can; it never fails into the exponential back-off and never raises a ceiling. Every decision of the table is validated by an independent Python oracle.
 * @see ../🟦️.ts */
const oracle=(mode:string,payload:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),mode,JSON.stringify(payload)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const peers:PlanPeerV1[]=[
 {origin:"g1-m01",ceilingMegabytes:6553,ready:true,ageMilliseconds:1000},
 {origin:"g1-m05",ceilingMegabytes:8192,ready:false,ageMilliseconds:1_043_000},
 {origin:"g1-m09",ceilingMegabytes:8192,ready:false,ageMilliseconds:5000},
 {origin:"g1-m04",ceilingMegabytes:6339,ready:true,ageMilliseconds:900_000},
 {origin:"g1-m07",ceilingMegabytes:6553,ready:false,ageMilliseconds:2000},
];

test("the memory refusal is read from the evidence of every worker failure, validated by the oracle",()=>{
 for(const row of cases.evidence)expect(readyPlanRefusalV1(row.lines),row.name).toEqual(oracle("refusal",row.lines));
 expect(readyPlanRefusalV1(cases.evidence[0]!.lines)).toEqual({kind:"unfundable",needMegabytes:8328,brokerMegabytes:6262});
 expect(readyPlanRefusalV1(cases.evidence[2]!.lines)?.kind,"the outer verdict wins over the nested text it quotes").toBe("unfundable");
 expect(readyPlanRefusalV1(cases.evidence[4]!.lines)).toEqual({kind:"nested",needMegabytes:2048,brokerMegabytes:768});
 expect(readyPlanRefusalV1(cases.evidence[6]!.lines)).toBeNull();
});

test("the ceiling of a machine is the one of the slice pool, validated by the oracle",()=>{
 for(const total of [0,4096,15848,16384,20000,65447,1_000_000])expect(planCeilingMegabytesV1(total),String(total)).toBe(oracle("ceiling",total));
});

test("the policy numbers equal the ones the slice pool is configured with",()=>{
 const resident=JSON.parse(readFileSync(join(import.meta.dir,"../../../../../🏡️resident/🧬️schema/🔣️.json"),"utf8")) as unknown;
 const find=(value:unknown,key:string):Record<string,number>|undefined=>{if(value===null||typeof value!=="object")return undefined;const record=value as Record<string,unknown>;if(key in record)return record[key] as Record<string,number>;for(const child of Object.values(record)){const hit=find(child,key);if(hit!==undefined)return hit;}return undefined;};
 expect(P.overGrantBasisPoints).toBe(find(resident,"sliceGrantGrowth")!.overGrantBasisPoints);
 expect(P.maximumMegabytes).toBe(find(resident,"sliceHostElasticity")!.maximumMegabytes);
 expect(P.hostCapBasisPoints).toBe(find(resident,"sliceHostElasticity")!.hostCapBasisPoints);
});

test("funding table: every case equals the oracle, 400 seeded cases and the named ones",()=>{
 let seed=20261201;const next=(bound:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%bound;};
 const named:{refusal:PlanRefusalV1;ceilingMegabytes:number;self:string;peers:PlanPeerV1[]}[]=cases.evidence.flatMap(row=>{const refusal=readyPlanRefusalV1(row.lines);return refusal===null?[]:[{refusal,ceilingMegabytes:6553,self:"g1-m07",peers}];});
 const random=Array.from({length:400},()=>{const kind=(["unfundable","nested","grew"] as const)[next(3)]!;return{refusal:{kind,needMegabytes:kind==="grew"?0:512+next(9000),brokerMegabytes:next(7000)},ceilingMegabytes:[0,2048,6339,6553,8192][next(5)]!,self:"g1-m"+String(next(10)).padStart(2,"0"),peers:Array.from({length:next(6)},()=>({origin:"g1-m"+String(next(10)).padStart(2,"0"),ceilingMegabytes:[2048,6339,6553,8192][next(4)]!,ready:next(2)===0,ageMilliseconds:next(1_200_000)}))};});
 const rows=[...named,...random],want=oracle("fundings",rows) as unknown[];
 for(const [index,row] of rows.entries())expect(readyPlanFundingV1(row),JSON.stringify(row)).toEqual(want[index] as PlanFundingV1);
});

test("the 8328 MB plan of m07 on a 16 GB fleet waits for the fleet, it does not fail and it names who could fund it",()=>{
 const refusal=readyPlanRefusalV1(cases.evidence[0]!.lines)!;
 const stale=readyPlanFundingV1({refusal,ceilingMegabytes:6553,self:"g1-m07",peers});
 expect(stale.action).toBe("fleet-wait");
 expect(stale.neededMegabytes).toBe(7242);
 expect(stale.candidates,"the stale peer m05 (1043 s) is not named, the fresh m09 is").toEqual(["g1-m09"]);
 const alone=readyPlanFundingV1({refusal,ceilingMegabytes:6553,self:"g1-m07",peers:peers.filter(peer=>peer.ceilingMegabytes<7242)});
 expect(alone.action).toBe("fleet-unfundable");
 expect(alone.bestMegabytes).toBe(6553);
 expect(alone.waitMilliseconds).toBeGreaterThan(stale.waitMilliseconds);
});

test("a need the own ceiling carries waits for memory, a nested plan retries sooner",()=>{
 const broker=readyPlanFundingV1({refusal:readyPlanRefusalV1(cases.evidence[1]!.lines)!,ceilingMegabytes:6553,self:"g1-m08",peers:[]});
 expect(broker).toMatchObject({action:"grant-wait",code:"plan-grant-wait",waitMilliseconds:P.grantWaitMilliseconds,neededMegabytes:2151});
 const nested=readyPlanFundingV1({refusal:readyPlanRefusalV1(cases.evidence[3]!.lines)!,ceilingMegabytes:6553,self:"g1-m03",peers:[]});
 expect(nested).toMatchObject({action:"grant-wait",waitMilliseconds:P.nestedWaitMilliseconds,neededMegabytes:2048});
 const grew=readyPlanFundingV1({refusal:readyPlanRefusalV1(cases.evidence[5]!.lines)!,ceilingMegabytes:6553,self:"g1-m04",peers:[]});
 expect(grew.action).toBe("grant-wait");
});

test("peers are read from the store rows of the origins with injected files and clock",()=>{
 const files:Record<string,string>={
  "/s/v1/origins/g1-m01/memory.json":JSON.stringify({host:{totalMegabytes:16384}}),"/s/v1/origins/g1-m01/ready.json":JSON.stringify({ready:true,updatedMs:99_000}),
  "/s/v1/origins/g1-m05/memory.json":JSON.stringify({host:{totalMegabytes:65447}}),"/s/v1/origins/g1-m05/ready.json":JSON.stringify({ready:false,updatedMs:10_000}),
  "/s/v1/origins/g1-m09/ready.json":JSON.stringify({ready:true,updatedMs:99_000}),
  "/s/v1/origins/g1-server/memory.json":"{broken",
 };
 const rows=readPlanPeersV1({store:"/s",now:100_000,list:()=>["g1-m01","g1-m05","g1-m09","g1-server"],read:file=>{if(file in files)return files[file]!;throw new Error("missing");}});
 expect(rows).toEqual([{origin:"g1-m01",ceilingMegabytes:6553,ready:true,ageMilliseconds:1000},{origin:"g1-m05",ceilingMegabytes:8192,ready:false,ageMilliseconds:90_000}]);
 expect(readPlanPeersV1({store:"/s",now:1,list:()=>{throw new Error("none");}})).toEqual([]);
});

test("texts of the three refusal codes and of the funding line exist in English and German with every field filled",()=>{
 const funding=readyPlanFundingV1({refusal:readyPlanRefusalV1(cases.evidence[0]!.lines)!,ceilingMegabytes:6553,self:"g1-m07",peers});
 for(const code of ["plan-grant-wait","plan-fleet-wait","plan-fleet-unfundable"] as const){
  const refusal=readyRefusalV1(code,{stage:"workspace",needed:funding.neededMegabytes,ceiling:funding.ceilingMegabytes,best:funding.bestMegabytes,peers:funding.candidates.join(", "),seconds:Math.round(funding.waitMilliseconds/1000)});
  expect(refusal.en,code).toContain("workspace");expect(refusal.de,code).toContain("workspace");
  expect(refusal.en).not.toMatch(/\{\w+\}/u);expect(refusal.de).not.toMatch(/\{\w+\}/u);
  expect(refusal.en).toContain("7242");expect(refusal.de).toContain("7242");
 }
 const line=readyPlanFundingLineV1(funding);
 expect(line).toContain("plan funding: need 7242 MB");expect(line).toContain("Plan-Finanzierung: Bedarf 7242 MB");expect(line).toContain("g1-m09");
});

const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const ended=(exit:number,tail:string[]=["end"]):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail});

function world(runs:ReadyRunResultV1[],plan:ReadyPortsV1["plan"],turns:number){
 const lease=mkdtempSync(join(tmpdir(),"ready-pf-"));scratch.push(lease);
 const stages=[stage("workspace")],digest=readyDigestsV1({platform:"macos",hash:()=>"c".repeat(64),stages});
 const shared={state:emptyReadyStateV1() as ReadyLocalStateV1,marker:false,now:1_000_000,calls:0,said:[] as string[],statuses:[] as Record<string,unknown>[]};
 const controller=new AbortController();let sleeps=0;
 const ports:ReadyPortsV1={
  server:false,stages,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(next=>setTimeout(next,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  ...plan===undefined?{}:{plan},
  run:async()=>{shared.calls++;return runs.shift()??ended(0);},
  status:{update:patch=>{shared.statuses.push(patch as Record<string,unknown>);}},say:line=>{shared.said.push(line);},
 };
 return{ports,controller,shared};
}

test("the stage that failed for memory waits by the funding decision, not by exponential back-off, and says it in both languages",async()=>{
 const plan={ceilingMegabytes:6553,self:"g1-m07",peers:()=>peers};
 const w=world(Array.from({length:8},()=>ended(1,[...cases.evidence[0]!.lines])),plan,4);
 const before=w.shared.now;
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.state.failure?.code).toBe("plan-fleet-wait");
 expect(w.shared.state.failure!.nextAttemptMs-w.shared.state.failure!.atMs).toBe(P.fleetWaitMilliseconds);
 expect(w.shared.state.failure!.tail.some(line=>line.includes("plan funding: need 7242 MB")&&line.includes("Plan-Finanzierung: Bedarf 7242 MB"))).toBe(true);
 const refusal=w.shared.statuses.map(row=>row.refusal as {code:string;en:string;de:string}|null|undefined).find(row=>row?.code==="plan-fleet-wait");
 expect(refusal?.en).toContain("g1-m09");expect(refusal?.de).toContain("g1-m09");expect(refusal?.en).toContain("7242");
 expect(w.shared.now,"the clock moved by the funding wait, injected").toBeGreaterThan(before);
 expect(w.shared.calls,"each wait is one attempt, no tight retry").toBeLessThanOrEqual(4);
});

test("a failure without a memory refusal, or on a machine without the port, keeps the exponential back-off code",async()=>{
 const plan={ceilingMegabytes:6553,self:"g1-m07",peers:()=>peers};
 const plain=world([ended(1,["Error: something else"])],plan,1);
 await runReadyV1(plain.ports,plain.controller.signal);
 expect(plain.shared.state.failure?.code).toBe("stage-failed");
 const bare=world([ended(1,[...cases.evidence[0]!.lines])],undefined,1);
 await runReadyV1(bare.ports,bare.controller.signal);
 expect(bare.shared.state.failure?.code).toBe("stage-failed");
 expect(readyPlanFieldsV1("stage-failed",plan,cases.evidence[0]!.lines)).toEqual({});
});
