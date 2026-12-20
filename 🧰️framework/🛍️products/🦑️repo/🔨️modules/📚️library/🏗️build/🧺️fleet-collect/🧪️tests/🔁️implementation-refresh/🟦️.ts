/** 🔁️ Contract: the signed `implementation-refresh` class of `repo fleet collect` promotes the live tree of the worker like `implementation` and then retires every resident host generation that started before the promotion ended (oldest first, busy ones included: SIGTERM drains), keeps the younger ones, reports a generation that cannot be retired without failing, retires nothing in a dry run and nothing when the promotion is refused. The selection equals an independent Python oracle on the JSON vectors.
 * @see ../../🔁️implementation-refresh/🟦️.ts */
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1}from"../../🟦️.ts";
import{collectImplementationRefreshV1,staleGenerationsV1,type ImplementationRefreshPortsV1,type ResidentGenerationV1}from"../../🔁️implementation-refresh/🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const signal=new AbortController().signal;
const world=(code:number|null,failing:readonly number[]=[]):ImplementationRefreshPortsV1&{starts:number;retired:number[]}=>{
 const state={starts:0,retired:[] as number[]};
 return Object.assign(state,{repo:()=>"/bin/repo",start:async()=>{state.starts++;return{code,tail:"Promoted the sealed snapshot abc"};},now:()=>vectors.promotedAtMs,generations:()=>vectors.generations as readonly ResidentGenerationV1[],retire:async(row:ResidentGenerationV1)=>{if(failing.includes(row.pid))return false;state.retired.push(row.pid);return true;}});
};

test("the class is requestable, never routine and owned by the worker",()=>{
 expect(FLEET_COLLECT_CLASSES_V1).toContain("implementation-refresh");
 expect((P.classes as readonly string[]).includes("implementation-refresh")).toBe(false);
 expect(Object.keys(realFleetCollectorsV1({root:"/w",environment:{}}))).toContain("implementation-refresh");
 expect(createFleetCollectRequestV1({requester:"g1-m01",target:"g1-m03",classes:["implementation-refresh"],dryRun:false,nowMs:1}).classes).toEqual(["implementation-refresh"]);
 expect(P.implementationRefresh.retireTimeoutMilliseconds).toBeGreaterThan(0);
});

test("the stale generations equal the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 expect(staleGenerationsV1(vectors.generations,vectors.promotedAtMs).map(row=>row.pid)).toEqual(JSON.parse(done.stdout));
 expect(JSON.parse(done.stdout)).toEqual([15,10,11,12]);
});

test("a run promotes first and then retires the stale generations, oldest first",async()=>{
 const fake=world(0),lines:string[]=[];
 const outcome=await collectImplementationRefreshV1("/w",fake,{dryRun:false,signal,report:line=>lines.push(line),environment:{}});
 expect(fake.starts).toBe(1);expect(fake.retired).toEqual([15,10,11,12]);
 expect(outcome.kept?.map(row=>row.reason)).toEqual(["promotion-output","resident-retired"]);
 expect(outcome.kept?.[1]).toMatchObject({count:4});
 expect(lines.filter(line=>line.startsWith("retired")).length).toBe(4);
});

test("a dry run starts nothing and retires nothing but names what would end",async()=>{
 const fake=world(0),lines:string[]=[];
 await collectImplementationRefreshV1("/w",fake,{dryRun:true,signal,report:line=>lines.push(line),environment:{}});
 expect(fake.starts).toBe(0);expect(fake.retired).toEqual([]);
 expect(lines.filter(line=>line.startsWith("would retire")).length).toBe(4);
});

test("a refused promotion fails the class and retires nothing",async()=>{
 const fake=world(1);
 await expect(collectImplementationRefreshV1("/w",fake,{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow(/promotion ended with 1/u);
 expect(fake.retired).toEqual([]);
});

test("a generation that cannot be retired is reported and fails nothing",async()=>{
 const fake=world(0,[12]);
 const outcome=await collectImplementationRefreshV1("/w",fake,{dryRun:false,signal,report:()=>{},environment:{}});
 expect(fake.retired).toEqual([15,10,11]);
 expect(outcome.kept?.find(row=>row.reason==="retire-failed")).toMatchObject({count:1});
});
