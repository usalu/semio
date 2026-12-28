/** 🗄️ Contract: the `content-store` class of `repo fleet collect` says how large the store is, where it is and what keeps its bytes, and a locked store is never a silent zero; SQLite judges the per-class sums of the vector.
 * @see ../../🔌️real/🟦️.ts */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{linkSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{processIdentityForPidV1}from"../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{leaseCasTransientV1,pinCasV1}from"../../../🗄️cas/📌️pins/🟦️.ts";
import{CAS_POLICY_V1}from"../../../🗄️cas/🧬️schema/🟦️.ts";
import{FleetCollectCasBusyV1,createFleetCollectRequestV1,fleetCollectTextV1,runFleetCollectRequestV1,type FleetCollectWorkerPortsV1}from"../../🟦️.ts";
import{casStoreOutcomeV1,realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import vector from"./🔣️.json"with{type:"json"};

async function store(){
 const home=mkdtempSync(join(tmpdir(),"fleet-content-")),root=join(home,".cache","semio","cas"),old=(Date.now()-3600000)/1000;
 for(const row of vector.objects){
  const hash=createHash("sha256").update(row.class).digest("hex"),path=join(root,"v1","o",hash.slice(0,2),hash.slice(2));
  mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(row.size));
  if(row.class!=="young")utimesSync(path,old,old);
  if(row.class==="pinned")await pinCasV1(root,CAS_POLICY_V1,"vector",[hash],600000,Date.now());
  if(row.class==="linked")linkSync(path,join(home,"link"));
  if(row.class==="leased")await leaseCasTransientV1(root,CAS_POLICY_V1,"vector",[hash],Date.now());
 }
 const run=()=>realFleetCollectorsV1({root:home,home,environment:{HOME:home}})["content-store"]!({dryRun:true,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
 return{home,root,run};
}

test("content store reports its size, root and kept bytes per protection class",async()=>{
 const{home,root,run}=await store(),db=new Database(":memory:");
 try{
  db.run("create table o(class text,size integer)");for(const row of vector.objects)db.query("insert into o values(?,?)").run(row.class,row.size);
  const expected=db.query("select class as reason,count(*) as count,sum(size) as bytes from o group by class").all() as {reason:string;count:number;bytes:number}[],total=(db.query("select sum(size) as bytes from o").get() as {bytes:number}).bytes;
  const out=await run(),status=out.kept![0]!,classes=out.kept!.slice(1);
  expect(vector.statuses).toContain(status.reason);expect(status).toMatchObject({count:1,bytes:total-out.bytes});
  expect(out.keptItems).toEqual([{path:root,bytes:status.bytes,reason:status.reason}]);
  const evicted=out.bytes>0?["unreferenced"]:[];
  expect([...classes].sort((a,b)=>a.reason<b.reason?-1:1)).toEqual(expected.filter(row=>!evicted.includes(row.reason)).sort((a,b)=>a.reason<b.reason?-1:1));
 }finally{db.close();rmSync(home,{recursive:true,force:true});}
});

test("a locked content store fails with its holder instead of freeing zero",async()=>{
 const{home,root,run}=await store();
 try{
  writeFileSync(join(root,"v1","gc.lock"),JSON.stringify({...processIdentityForPidV1(process.pid),nonce:"0".repeat(32),atMs:Date.now(),progressAtMs:Date.now()}));
  const failure=await run().then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(FleetCollectCasBusyV1);expect(failure.casLock).toMatchObject({state:"observed",pid:process.pid});expect(failure.message).not.toContain("Cache host");
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("the content store rows fit the signed result record and have both texts",async()=>{
 const{home,run}=await store();
 try{
  const ports:FleetCollectWorkerPortsV1={origin:"worker",io:{origins:()=>[],files:()=>[],read:()=>undefined,present:()=>true,write:()=>{},remove:()=>{}},signing:{sign:()=>({origin:"worker",signature:"s"}),verify:async()=>true},now:Date.now,busy:()=>null,collectors:{"content-store":run},report:()=>{}};
  const result=await runFleetCollectRequestV1(ports,createFleetCollectRequestV1({requester:"worker",target:"worker",classes:["content-store"],dryRun:true,nowMs:Date.now()}));
  expect(result.classes[0]!.state).toBe("dry-run");expect(result.classes[0]!.kept.length).toBeGreaterThan(1);
  for(const reason of vector.reasons)for(const language of ["en","de"] as const)expect(fleetCollectTextV1(language,`reason.${reason}`).length).toBeGreaterThan(0);
 }finally{rmSync(home,{recursive:true,force:true});}
});


test("unit-cache custody is distinguished from a live process",()=>{
 const row=vector.holderReason,db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ?1='held' then 'unit-cache-held' else ?1 end as reason").get(row.source) as {reason:string};
  const result=casStoreOutcomeV1("/store",{status:"idle",dryRun:true,freedBytes:0,classes:{[row.source]:{objects:1,bytes:4}}} as never);
  expect(oracle.reason).toBe(row.expected);expect(result.kept![1]!.reason).toBe(oracle.reason);
  for(const language of ["en","de"] as const){expect(fleetCollectTextV1(language,`reason.${row.expected}`)).toBe(row[language]);expect(fleetCollectTextV1(language,`reason.${row.expected}`)).not.toBe(fleetCollectTextV1(language,`reason.${row.live}`));}
 }finally{db.close();}
});
