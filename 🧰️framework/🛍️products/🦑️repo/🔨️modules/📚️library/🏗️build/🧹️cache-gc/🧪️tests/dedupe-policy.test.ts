import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{loadProductFunctionsSyncV1}from"../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import policy from"../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json";
import fixture from"./dedupe-policy.json";
import adoption from"../../🗄️cas/🧬️schema/🔣️.json";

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

/** 🔒️ Contract: a published dependency generation is write-once. Every rewriter of the cache (the duplicate census and the CAS adoption) replaces a file by a clone with a new inode, a new change time and a modification time cut to milliseconds, which the immutable Store input identity check (`Immutable Store input named identity changed`, g1-server-918 and g1-server-895) refuses; so no declared dedupe target and no adoption place may lie in, or contain, the generation store `.cache/b/d/m/j`. Oracle: SQLite prefix queries over the declared policies. */
test("no rewriter of the cache enters the write-once dependency generation store",()=>{
 const db=new Database(":memory:");
 try{
  const store=fixture.writeOnceStore;
  db.exec("create table targets(id text, partition text, directory text)");db.exec("create table places(id text, path text)");
  for(const row of policy.dedupe)db.query("insert into targets values(?,?,?)").run(row.id,row.partition,(row as {directory?:string}).directory??"");
  for(const row of adoption.definitions.Adoption.const.places)db.query("insert into places values(?,?)").run(row.id,row.path);
  expect(db.query("select id from targets where partition=?1 and (directory=?2 or directory like ?2||'/%' or directory='')").all(store.partition,store.directory)).toEqual([]);
  expect(db.query("select id from places where path=?1 or path like ?1||'/%' or ?1 like path||'/%'").all(store.workspacePath)).toEqual([]);
 }finally{db.close();}
});
