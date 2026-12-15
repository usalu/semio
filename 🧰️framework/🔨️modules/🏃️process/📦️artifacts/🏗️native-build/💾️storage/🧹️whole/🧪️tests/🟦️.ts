import leasePolicy from"../../../../../🔒️leases/🧭️order/🔣️policy.json"with{type:"json"};
import{readLeaseOrderPolicyV1,classifyLeaseResourceV1,checkHoldAndWaitV1,checkLeaseOrderV1}from"../../../../../🔒️leases/🧭️order/🟦️.ts";
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};
import{nativeRecomputableRetirementPayloadRootV1,nativeRecomputableRetirementPayloadBoundV1,nativeRecomputableRetirementManifestV1,disposeNativeRecomputablePayloadV1,type NativeRecomputableRetirementProgressV1,nativeRecomputableRetirementDetachedV1,nativeRecomputableRetirementVerdictV1,nativeRecomputableRetirementAllocationV1,nativeRecomputableRetirementWholeV1,nativeRecomputableRetirementSubsetV1,nativeRecomputableRetirementBindingV1,nativeRecomputableRetirementEvidenceV1,nativeRecomputableRetirementProjectedPathV1,readNativeRecomputableRetirementV1,requireNativeRecomputableRetirementStateV1,rescanNativeRecomputableRetirementRecordV1}from"../🟦️.ts";
import{appendNativeImageShardEventV1}from"../../🍎️image/🧩️shard/🟦️.ts";
import{nativeRecomputableRetirementCrossingV1,nativeRecomputableRetirementSupersededV1}from"../🟦️.ts";
import{readNativeImageRetirementFileV1}from"../../📄️retirement-file/🟦️.ts";
import{mkdtempSync,mkdirSync,writeFileSync,utimesSync,chmodSync,rmSync,existsSync,readdirSync,linkSync,realpathSync}from"node:fs";import{spawnSync}from"node:child_process";import{nativeDirectoryProtocolV1}from"../../📁️directory/🟦️.ts";
import{tmpdir}from"node:os";
import{join}from"node:path";
test("Native whole recomputable retirement rejects foreign persistent and incomplete charges against Ajv",()=>{const ajv=new Ajv({strict:false});ajv.addSchema(schema);const validate=ajv.getSchema(schema.$id+"#/definitions/Allocation")!;for(const row of fixture.cases){const oracle=row.allocations.length===1&&!!validate(row.allocations[0]);expect(oracle).toBe(row.accepted);expect(nativeRecomputableRetirementAllocationV1(row.allocations)).toBe(oracle);}});
test("Native durable terminal continuation matches SQLite exact remaining-subset relation",()=>{const db=new Database(":memory:");try{db.exec("create table expected(path text primary key,stamp text);create table remaining(path text primary key,stamp text)");for(const row of fixture.continuation){db.exec("delete from expected;delete from remaining");for(const value of row.expected)db.query("insert into expected values(?,?)").run(value[0]!,value[1]!);for(const value of row.remaining)db.query("insert into remaining values(?,?)").run(value[0]!,value[1]!);const oracle=(db.query("select count(*) as count from remaining left join expected using(path) where expected.path is null or expected.stamp<>remaining.stamp").get()as{count:number}).count===0;expect(oracle).toBe(row.accepted);expect(nativeRecomputableRetirementSubsetV1(row.expected,row.remaining)).toBe(oracle);}for(const row of fixture.evidence){db.exec("delete from expected;delete from remaining");const expected=[["","directory"],["image.json","file"],[row.platform==="darwin"?"fixed.dmg":"fixed.dir","file"],["m","directory"],...(row.platform==="darwin"?[]:[["v","directory"],["v/storage-events.jsonl","file"]])];for(const item of expected)db.query("insert into expected values(?,?)").run(item[0]!,item[1]!);for(const item of row.rows)db.query("insert into remaining values(?,?)").run(item[0]!,item[1]!);const oracle=(db.query("select count(*) as count from remaining left join expected using(path) where expected.path is null or expected.stamp<>remaining.stamp").get()as{count:number}).count===0;expect(oracle).toBe(row.accepted);expect(nativeRecomputableRetirementEvidenceV1(row.platform,row.rows.map(item=>({path:item[0]!,kind:item[1]!})))).toBe(oracle);}for(const row of fixture.projections){const oracle=(db.query("select ?+8+1+?<=256 as accepted").get(row.directoryUnits,row.suffixUnits)as{accepted:number}).accepted===1;expect(oracle).toBe(row.accepted);expect(nativeRecomputableRetirementProjectedPathV1("/"+"x".repeat(row.directoryUnits-1),"x".repeat(row.suffixUnits))).toBe(oracle);}const live=readLeaseOrderPolicyV1(leasePolicy),validateCase=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/CoordinatorLeaseCase"});db.exec("create table lease_class(id text,rank integer,kind text,value text);create table lease_edge(source text,target text,kind text,fp text,tp text)");for(const row of live.classes)for(const match of row.match)db.query("insert into lease_class values(?,?,?,?)").run(row.id,row.rank,match.kind,match.value);for(const row of live.allowed)db.query("insert into lease_edge values(?,?,?,?,?)").run(row.from,row.to,row.binding?.kind??null,row.binding?.fromPrefix??null,row.binding!==undefined&&"toPrefix"in row.binding?row.binding.toPrefix:null);const classification=(resource:string)=>(db.query("select id,rank from lease_class where (kind='exact' and value=?1) or (kind='prefix' and substr(?1,1,length(value))=value) order by kind='exact' desc,length(value) desc limit 1").get(resource)as{id:string;rank:number}|null)??{id:"unclassified",rank:0};for(const row of fixture.coordinatorOrder){expect(validateCase(row)).toBe(true);const heldClass=classification(row.heldResource),requestedClass=classification(row.requestedResource),allowed=(db.query("select count(*) as count from lease_edge where source=?1 and target=?2 and (kind is null or (kind='same-directory-suffix' and ?3=?4 and substr(?5,1,length(fp))=fp and substr(?6,1,length(tp))=tp and length(?5)>length(fp) and substr(?5,length(fp)+1)=substr(?6,length(tp)+1)))").get(heldClass.id,requestedClass.id,row.heldDirectory,row.requestedDirectory,row.heldResource,row.requestedResource)as{count:number}).count>0,oracle=row.waitedMilliseconds>=live.holdAndWait.graceMilliseconds&&!allowed;expect(oracle).toBe(row.refused);expect(classifyLeaseResourceV1(live,row.heldResource).id).toBe(heldClass.id);expect(classifyLeaseResourceV1(live,row.requestedResource).id).toBe(requestedClass.id);const held=[{directory:row.heldDirectory,resource:row.heldResource,mode:"exclusive"as const,atMs:1,task:1}],request={directory:row.requestedDirectory,resource:row.requestedResource,mode:"exclusive"as const,nonblocking:false};expect(checkHoldAndWaitV1(live,held,request,row.waitedMilliseconds)!==undefined).toBe(oracle);expect(checkLeaseOrderV1(live,held,request)!==undefined).toBe(requestedClass.rank>0&&heldClass.rank>requestedClass.rank&&!allowed);}expect(live.holdAndWait.graceMilliseconds).toBe(15000);expect(live.holdAndWait.pollMilliseconds).toBe(250);expect(live.rules.holdAndWait).toBe("enforce");expect(live.rules.selfDeadlock).toBe("enforce");expect(live.rules.cycle).toBe("enforce");}finally{db.close();}});
test("Native terminal identities rebind reboot devices and refuse changed remaining inodes",()=>{for(const row of fixture.bindings){const expected=[{path:"",kind:"directory"as const,identity:{dev:row.recordedDevice,ino:"2",mode:448},size:"0"},{path:"data",kind:"file"as const,identity:{dev:row.recordedDevice,ino:row.recordedInode,mode:384},size:"12"}],actual=[{...expected[0]!,identity:{...expected[0]!.identity,dev:row.currentDevice}},{...expected[1]!,identity:{...expected[1]!.identity,dev:row.currentDevice,ino:row.currentInode}}],before=[{path:"/parent",identity:{dev:row.recordedDevice,ino:"1",mode:448}}],after=[{path:"/parent",identity:{dev:row.currentDevice,ino:"1",mode:448}}];expect(nativeRecomputableRetirementBindingV1(expected,actual,before,after)).toBe(row.accepted);}});
test("Native whole retirement refuses invented opaque tokens before physical access",()=>{expect(()=>readNativeRecomputableRetirementV1(Object.freeze({})as never,{}as never)).toThrow("Actual original recomputable retirement token required");expect(()=>requireNativeRecomputableRetirementStateV1(Object.freeze({})as never,"/unopened",1)).toThrow("Actual original recomputable retirement token required");});

test("Native whole retirement verdicts name why a journal refuses, agreeing with an independent SQLite classification",()=>{const db=new Database(":memory:");try{db.exec("create table alloc(id text,owner text,kind text,phase text,namespace integer,child integer)");for(const row of fixture.verdicts){db.exec("delete from alloc");for(const value of row.allocations as {id:string;owner:string;kind:string;phase:string;namespace?:unknown;child?:unknown}[])db.query("insert into alloc values(?,?,?,?,?,?)").run(value.id,value.owner,value.kind,value.phase,value.namespace?1:0,value.child?1:0);const oracle=db.query("select case when count(*)=0 then 'empty' when sum(kind='persistent-state')>0 then 'persistent-state' when count(*)>1 then case when sum(phase='committed' and namespace=0 and child=0 and kind='compiler-workspace')=count(*) and count(distinct id)=count(*) and count(distinct owner)=count(*) then 'lane-charges' else 'foreign-charge' end when sum(phase='committed' and namespace=0 and child=0 and kind in('compiler-workspace','compiler-state','artifact-publication','artifact-restore'))=1 then 'admitted' else 'incomplete-charge' end verdict from alloc").get() as{verdict:string};expect(oracle.verdict,row.name).toBe(row.verdict);expect(nativeRecomputableRetirementVerdictV1(row.allocations),row.name).toBe(row.verdict as ReturnType<typeof nativeRecomputableRetirementVerdictV1>);expect(nativeRecomputableRetirementAllocationV1(row.allocations),row.name).toBe(row.verdict==="admitted");expect(nativeRecomputableRetirementWholeV1(row.allocations),row.name).toBe(row.verdict==="admitted"||row.verdict==="lane-charges");}}finally{db.close();}});
test("Native terminal record rescans adopt metadata-only churn, refuse changed bytes and report progress",()=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"semio-record-")),path=join(directory,"x.retire.json");
 try{
  writeFileSync(path,"{\"a\":1}\n",{mode:0o600});
  const held=readNativeImageRetirementFileV1(path,1024),seen:number[]=[];
  utimesSync(path,new Date(1e12),new Date(1e12));chmodSync(path,0o640);
  const settled=rescanNativeRecomputableRetirementRecordV1(path,held,row=>seen.push(row.entries));
  expect(settled.stamp).not.toBe(held.stamp);expect(settled.bytes.equals(held.bytes)).toBe(true);expect(seen).toEqual([]);
  writeFileSync(path,"{\"a\":2}\n");
  expect(()=>rescanNativeRecomputableRetirementRecordV1(path,held)).toThrow("original-native-terminal-record-changed");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("Native whole retirement names a live shard mount point as the reason a terminal inventory may not cross, any other crossing stays foreign",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-crossing-"));
 try{
  const mount=join(directory,"m","u","w");
  expect(nativeRecomputableRetirementCrossingV1(directory,mount)).toBe("Terminal capsule crosses filesystem boundary");
  appendNativeImageShardEventV1(directory,{type:"born",id:"w",key:"w",root:0,path:"u/w",capacityBytes:1073741824,atMs:1});
  expect(nativeRecomputableRetirementCrossingV1(directory,mount)).toBe("Live image shard must be retired before its partition: "+mount);
  expect(nativeRecomputableRetirementCrossingV1(directory,join(directory,"m","u"))).toBe("Terminal capsule crosses filesystem boundary");
  appendNativeImageShardEventV1(directory,{type:"retired",id:"w",atMs:2});
  expect(nativeRecomputableRetirementCrossingV1(directory,mount)).toBe("Terminal capsule crosses filesystem boundary");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a detached image whose underlying mount directory was guarded read-only by an earlier detach is still the original one, a widened, replaced or foreign one is not",()=>{
 const published={ino:"2772539",mode:0o40755};
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772539,mode:0o40755,dev:1},1)).toBe(true);
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772539,mode:0o40555,dev:1},1)).toBe(true);
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772539,mode:0o40777,dev:1},1)).toBe(false);
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772540,mode:0o40555,dev:1},1)).toBe(false);
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772539,mode:0o40555,dev:2},1)).toBe(false);
 expect(nativeRecomputableRetirementDetachedV1(published,{ino:2772539,mode:0o100555,dev:1},1)).toBe(false);
});

const control=(controller:AbortController=new AbortController())=>({signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}})as never;
const capsule=(payloadFiles:number)=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"semio-capsule-")),volume=join(directory,"v");
 mkdirSync(join(directory,"m"));mkdirSync(join(volume,"g","deep"),{recursive:true});writeFileSync(join(directory,"image.json"),"{}");writeFileSync(join(directory,"fixed.dir"),"x");writeFileSync(join(volume,"storage-events.jsonl"),"");writeFileSync(join(volume,"f.bin"),"b");
 for(let index=0;index<payloadFiles;index++)writeFileSync(join(volume,"g",index%2?"deep":".","n"+index),"");
 return directory;
};
test("Native whole retirement payload roots equal an independent Python classification of the directory-partition layout",()=>{
 expect(nativeDirectoryProtocolV1().volume).toBe(fixture.payloadRoots.volume);
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout)as boolean[];
 expect(oracle.length).toBe(fixture.payloadRoots.cases.length);
 fixture.payloadRoots.cases.forEach((row,index)=>{expect(oracle[index],row.name).toBe(row.root);expect(nativeRecomputableRetirementPayloadRootV1(row.platform,row.path),row.name).toBe(row.root);});
});
test("Native whole retirement lists the skeleton of a directory capsule within the manifest bound however many payload entries it holds",async()=>{
 const directory=capsule(fixture.manifest.payloadFiles);
 try{
  const rows=await nativeRecomputableRetirementManifestV1(directory,control(),"linux",fixture.manifest.maximumEntries);
  expect(rows.map(row=>row.path).sort()).toEqual([...fixture.manifest.skeleton].sort());
  await expect(nativeRecomputableRetirementManifestV1(directory,control(),"darwin",fixture.manifest.maximumEntries)).rejects.toThrow("Native terminal manifest bound exceeded");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("Native whole retirement disposes a payload tree in bounded batches, reports progress and leaves its root",async()=>{
 const directory=capsule(2600),root=join(directory,"v","g"),seen:NativeRecomputableRetirementProgressV1[]=[];
 try{
  const removed=await disposeNativeRecomputablePayloadV1(root,directory,10000,control(),row=>seen.push(row));
  expect(removed).toBe(2600+1);
  expect(existsSync(root)).toBe(true);expect(readdirSync(root)).toEqual([]);expect(existsSync(join(directory,"v","f.bin"))).toBe(true);
  expect(seen.length).toBeGreaterThan(1);expect(seen.every(row=>row.phase==="remove"&&row.maximumEntries===10000)).toBe(true);
  expect(seen.map(row=>row.entries)).toEqual([...seen.map(row=>row.entries)].sort((a,b)=>a-b));
  expect(await disposeNativeRecomputablePayloadV1(root,directory,10000,control())).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("Native whole retirement refuses a payload beyond the entry bound of its envelope, a cancelled disposal and a shared file, each without a further removal",async()=>{
 const roots:string[]=[];
 try{
  const bounded=capsule(300);roots.push(bounded);
  await expect(disposeNativeRecomputablePayloadV1(join(bounded,"v","g"),bounded,100,control())).rejects.toThrow("Native terminal payload bound exceeded");
  const cancelled=capsule(300),controller=new AbortController();roots.push(cancelled);controller.abort();
  const before=readdirSync(join(cancelled,"v","g")).length;
  await expect(disposeNativeRecomputablePayloadV1(join(cancelled,"v","g"),cancelled,10000,control(controller))).rejects.toThrow();
  expect(readdirSync(join(cancelled,"v","g")).length).toBe(before);
  const shared=capsule(300);roots.push(shared);linkSync(join(shared,"v","g","n0"),join(shared,"shared"));
  await expect(disposeNativeRecomputablePayloadV1(join(shared,"v","g"),shared,10000,control())).rejects.toThrow("Exact ordinary single-owner terminal entry required");
  expect(existsSync(join(shared,"v","g","n0"))).toBe(true);
 }finally{for(const directory of roots)rmSync(directory,{recursive:true,force:true});}
});
test("Native whole retirement bounds a payload by the declared entry bound of its directory envelope, never below the directory protocol floor",()=>{
 expect(nativeRecomputableRetirementPayloadBoundV1(1)).toBe(nativeDirectoryProtocolV1().maximumEntries);
 expect(nativeRecomputableRetirementPayloadBoundV1(2**40)).toBeGreaterThan(nativeRecomputableRetirementPayloadBoundV1(2**30));
 expect(nativeRecomputableRetirementPayloadBoundV1(2**40)).toBeGreaterThan(schema.definitions.Protocol.const.maximumEntries);
});

test("Native terminal record of a vanished capsule is superseded only when another capsule stands at the path and nothing is quarantined",()=>{
 const recorded={dev:"16777230",ino:"2475274"};
 expect(nativeRecomputableRetirementSupersededV1(recorded,{dev:"16777230",ino:"441403841"},false)).toBe(true);
 expect(nativeRecomputableRetirementSupersededV1(recorded,{dev:"16777231",ino:"2475274"},false)).toBe(true);
 expect(nativeRecomputableRetirementSupersededV1(recorded,{dev:"16777230",ino:"2475274"},false)).toBe(false);
 expect(nativeRecomputableRetirementSupersededV1(recorded,{dev:"16777230",ino:"441403841"},true)).toBe(false);
 expect(nativeRecomputableRetirementSupersededV1(recorded,undefined,false)).toBe(false);
});
