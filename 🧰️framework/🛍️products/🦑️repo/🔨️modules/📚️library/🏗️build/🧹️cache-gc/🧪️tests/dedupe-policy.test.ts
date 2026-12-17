import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{loadProductFunctionsSyncV1}from"../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import policy from"../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json";
import fixture from"./dedupe-policy.json";

test("dedupe never probes immutable tool generations",async()=>{
 const db=new Database(":memory:"),calls:string[]=[],output:string[]=[];
 try{
  db.exec("create table targets(id text, partition text)");for(const row of policy.dedupe)db.query("insert into targets values(?,?)").run(row.id,row.partition);
  expect(db.query("select id from targets where partition=?").all(fixture.protectedPartition)).toEqual([]);
  expect((db.query("select id from targets order by id").all() as {id:string}[]).map(row=>row.id)).toEqual([...fixture.retainedTargets].sort());
  const run=loadProductFunctionsSyncV1(new URL("../⌨️command/🟦️.ts",import.meta.url),["runDedupeV1"],{machinePolicyV1:()=>policy,budgetPolicy:{partitions:{tools:{directory:".cache/b/t"}}},nativeFreeSpaceSyncV1:()=>undefined,join:(...parts:string[])=>parts.join("/"),createNativeDirectorySharedReaderV1:()=>{calls.push("probe");throw Error("immutable tree accessed");}}).runDedupeV1;
  expect(await run({workspace:"/repo",environment:{},machinePolicy:policy,partitions:{tools:{directory:".cache/b/t"}},leaseDirectory:"/leases",write:(line:string)=>output.push(line)}, {json:true,dryRun:false,only:new Set([fixture.protectedPartition])},"en",{signal:new AbortController().signal,progress:()=>{calls.push("run");}})).toBe(0);
  expect(calls).toEqual([]);expect(JSON.parse(output[0]!).targets).toEqual([]);
 }finally{db.close();}
});
