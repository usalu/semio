/** 💾️ Contract: a lane is admitted to the image only when its free bytes and the idle lanes that could go cover the growth of the lane and the growth the running builds still reserve (learned from the lanes that ran, else the declared default); the first build is never held. The rule is written three times over one corpus: production, an independent Python oracle and the native Rust pool.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{requireTestToolV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{laneDemandBytesV1}from"../../../🟦️.ts";
import{planPoolDiskAdmissionV1,poolLaneFootprintBytesV1,poolLaneReservedBytesV1,type PoolLaneV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";

const lanes=(rows:readonly Record<string,unknown>[]):PoolLaneV1[]=>rows.map(row=>({lastUsedMs:0,crateKey:"",...row}) as PoolLaneV1);

test("production, the Python oracle and the corpus agree on every disk admission",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const verdicts=JSON.parse(run.stdout).admission;
 expect(corpus.admission.length).toBeGreaterThanOrEqual(15);
 for(const[index,row]of corpus.admission.entries()){
  const got=planPoolDiskAdmissionV1(lanes(row.lanes),row.chosen??undefined,row.flavour??undefined,row.freeBytes??undefined)??null;
  expect(got,row.id+" production").toEqual(row.expect);expect(verdicts[index],row.id+" oracle").toEqual(row.expect);
 }
});

test("the declared footprint is the policy and the reservation shrinks as the running build grows",()=>{
 expect(UNIT_CACHE_POLICY_V1.gc.laneFootprintBytes).toBe(corpus.declaredFootprintBytes);
 const pool=lanes([{id:"a",claimed:true,bytes:null,flavour:"r"},{id:"b",claimed:false,bytes:12*corpus.gib,flavour:"r"}]);
 expect(poolLaneFootprintBytesV1(pool,"r")).toBe(12*corpus.gib);expect(poolLaneFootprintBytesV1(pool,"x")).toBe(corpus.declaredFootprintBytes);
 expect(poolLaneReservedBytesV1(pool)).toBe(12*corpus.gib);
 expect(poolLaneReservedBytesV1(lanes([{id:"a",claimed:true,bytes:5*corpus.gib,flavour:"r"},{id:"b",claimed:false,bytes:12*corpus.gib,flavour:"r"}]))).toBe(7*corpus.gib);
 expect(poolLaneReservedBytesV1(pool,"a")).toBe(0);
});

test("a lane that failed as disk full records at least the capacity of its image as its demand, the observed peak is only a lower bound, and the oracle agrees",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout).demand;expect(corpus.demand.length).toBeGreaterThanOrEqual(5);
 for(const[index,row]of corpus.demand.entries()){expect(laneDemandBytesV1(row.full,row.capacityBytes,row.observedBytes),row.id).toBe(row.expect);expect(oracle[index],row.id+" oracle").toBe(row.expect);}
});
