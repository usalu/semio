/** 🕰️ Contract: a run submitted again after the gate preempted it (exit 75) carries its first submission time, so the gate queues it at its old place instead of at the back; `--queued-since` reads like an independent Python implementation over the shared vectors, the request carries it and a preempted run prints the advice to re-run with it.
 * @see ../../⌨️command/🟦️.ts (`queuedSinceOfV1`, `prepareCapacityRunV1`, `retryAdviceV1`)
 * @see ../🪪️queued-since/🟦️.ts (the gate keeps the place of a request that carries the time) */
import{expect,test}from"bun:test";
import{join}from"node:path";
import{requireTestToolV1}from"../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../🟦️.ts";
import{PREEMPTED_EXIT_V1,prepareCapacityRunV1,queuedSinceOfV1,retryAdviceV1}from"../../⌨️command/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const read=(head:readonly string[])=>{try{return queuedSinceOfV1(head,fixture.now)??null;}catch{return"refused";}};

type ReadingV1=ReturnType<typeof read>;
/** 🧪️ Reads the output of the Python oracle into the type of a reading (a time, none, or the refusal); anything else fails here, at the loader. */
const readOracleV1=(text:string):ReadingV1[]=>{
 const rows:unknown=JSON.parse(text);
 if(!Array.isArray(rows))throw new TypeError("the oracle must print an array");
 return rows.map((row:unknown):ReadingV1=>{if(row===null||row==="refused"||typeof row==="number")return row;throw new TypeError("the oracle printed a reading of no known kind");});
};
test("--queued-since equals the independent python reading",()=>{
 const oracle=readOracleV1(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]).stdout.toString());
 expect(fixture.rows.map(row=>read(row.head))).toEqual(oracle);
 expect(oracle).toEqual(fixture.rows.map(row=>row.queuedSinceMs));
});

test("the prepared request carries the original submission time and nothing else changes",async()=>{
 const context={environment:{} as NodeJS.ProcessEnv},since=Date.now()-5000;
 const plain=await prepareCapacityRunV1(["--memory=1024","--cpu=1"],["true"],context,BUILD_HOST_CAPACITY_POLICY_V1,()=>"same-request-id");
 const again=await prepareCapacityRunV1(["--memory=1024","--cpu=1","--queued-since="+since],["true"],context,BUILD_HOST_CAPACITY_POLICY_V1,()=>"same-request-id");
 expect("queuedSinceMs"in plain.request).toBe(false);
 expect(again.request).toEqual({...plain.request,queuedSinceMs:since});
 await expect(prepareCapacityRunV1(["--memory=1024","--queued-since="+(Date.now()+60000)],["true"],context,BUILD_HOST_CAPACITY_POLICY_V1,()=>"same-request-id")).rejects.toThrow("--queued-since");
});

test("a preempted run names the exit code and the time to re-run with",()=>{
 expect(PREEMPTED_EXIT_V1).toBe(75);
 expect(retryAdviceV1(1799999000000)).toContain("capacity-retry --queued-since=1799999000000");
});
