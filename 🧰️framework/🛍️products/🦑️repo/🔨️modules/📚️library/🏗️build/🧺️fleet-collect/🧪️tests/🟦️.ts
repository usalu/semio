/** 🧺️ Contract: `repo fleet collect` writes a signed request that names closed classes for one worker, the worker's own role verifies it and runs its own collectors, and the requester waits a bounded time for the signed result; the leaked-image class removes only what its decision table releases; an independent Python oracle judges the table and the state machine.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{FLEET_COLLECT_CLASSES_V1,relieveFleetCollectPressureV1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectPickupV1,createFleetCollectRequestV1,createFleetCollectWorkerStateV1,fleetCollectLastV1,fleetCollectNamesV1,fleetCollectProblemV1,fleetCollectStateV1,fleetCollectTransitionV1,pickUpFleetCollectV1,readFleetCollectRequestV1,readFleetCollectResultV1,readFleetCollectPickupOwnersV1,waitFleetCollectV1,writeFleetCollectRequestV1,type FleetCollectCollectorV1,type FleetCollectIoV1,type FleetCollectSigningV1,type FleetCollectWorkerPortsV1}from"../🟦️.ts";
import{collectLeakedImagesV1,decideLeakedImageV1,scanLeakedImagesV1,type LeakedImageFactsV1,type LeakedImagePortsV1}from"../🧹️leaked-images/🟦️.ts";
import{attachedImagesFromLosetupV1,attachedImagesFromPlistV1,casCollectionOutcomeV1,cacheHostFleetCollectorsV1,imageHoldersFromLsofV1,realFleetCollectorsV1}from"../🔌️real/🟦️.ts";
import{createCasStoreV1}from"../../🗄️cas/🗃️store/🟦️.ts";
import{collectCasV1}from"../../🗄️cas/🧹️collector/🟦️.ts";
import{CAS_POLICY_V1}from"../../🗄️cas/🧬️schema/🟦️.ts";
import Ajv from "ajv";
import{fleetCollectArgumentsV1,fleetCollectLinesV1,runFleetCollectCliV1}from"../⌨️command/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};
import ownerVectors from"./🧫️fixtures/owner-observation.json"with{type:"json"};
import previewVectors from"./🧫️fixtures/unreferenced-preview.json"with{type:"json"};
import previewBlobs from"./🧫️fixtures/unreferenced-blobs.json"with{type:"json"};
import lockVectors from"./🧫️fixtures/cas-lock-observation.json"with{type:"json"};
import findingsSchema from"../../🚢️fleet-status/🧬️schema/🔣️.json"with{type:"json"};
import corpus from"../../🚢️fleet-status/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import{formatFleetReportV1,formatFleetSummaryV1,summarizeFleetReportV1,summarizeFleetV1,validateFleetReportV1,validateFleetSummaryV1,type FleetFactsV1}from"../../🚢️fleet-status/🟦️.ts";

const SCHEMA=join(import.meta.dir,"..","🧬️schema","🔣️.json"),HOUR=3600000,NOW=Date.UTC(2026,10,29,12,0,0);
const oracle=(work:Record<string,unknown>):{decisions:{action:string;reason:string}[];states:string[];transitions:boolean[]}=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),SCHEMA],{input:JSON.stringify(work),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

const memory=()=>{
 const dirs=new Map<string,Map<string,string>>(),dir=(origin:string)=>{if(!dirs.has(origin))dirs.set(origin,new Map());return dirs.get(origin)!;};
 const io:FleetCollectIoV1={origins:()=>[...dirs.keys()].sort(),files:origin=>[...dir(origin).keys()].sort(),read:(origin,name)=>dirs.get(origin)?.get(name),present:(origin,name)=>dirs.get(origin)?.has(name)??false,write:(origin,name,text)=>{dir(origin).set(name,text);},remove:(origin,name)=>{dirs.get(origin)?.delete(name);}};
 return{io,dir};
};
const signingOf=(origin:string):FleetCollectSigningV1=>{
 const mark=(who:string,role:string,label:string,text:string)=>`sig:${who}:${role}:${label}:${createHash("sha256").update(text).digest("hex")}`;
 return{sign:(role,label,text)=>({origin,signature:mark(origin,role,label,text)}),verify:async(who,role,label,text,signature)=>signature===mark(who,role,label,text)};
};

test("source snapshot namespace is kept by real overlay preview and explicit cleanup",async()=>{
 const {landOverlayBaseV1}=await import("../../🚉️land/🏠️overlay-base/🟦️.ts"),{cleanRemoteRootsV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),{readSnapshotPolicyV1}=await import("../../📸️snapshot/🟦️.ts"),db=new Database(":memory:");
 const root=mkdtempSync(join(tmpdir(),"fleet-snapshot-")),env={SEMIO_LAND_CACHE:join(root,"land")},base=landOverlayBaseV1(root,env),snapshot=readSnapshotPolicyV1().storage.directory;
 try{
  const rows=JSON.parse(await Bun.file(join(import.meta.dir,"🧫️fixtures/snapshot-namespace.json")).text()) as {name:string;protected:boolean}[];
  for(const row of rows){expect(row.protected).toBe((db.query("select lower(?) = lower(?) as protected").get(row.name,snapshot) as {protected:number}).protected===1);if(row.name==="S")continue;mkdirSync(join(base,row.name),{recursive:true});writeFileSync(join(base,row.name,"file"),"x");const old=(Date.now()-7*HOUR)/1000;utimesSync(join(base,row.name),old,old);}
  const out=await realFleetCollectorsV1({root,environment:env}).overlays!({dryRun:true,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
  expect(out.items?.map(row=>row.path)).not.toContain(snapshot);expect(out.keptItems).toContainEqual({path:snapshot,bytes:0,reason:"protected"});
  const cleaned=await cleanRemoteRootsV1({base,checkout:root,stores:[],names:[snapshot,snapshot.toUpperCase()]});expect(cleaned.removed).toEqual([]);expect(cleaned.kept).toEqual([{name:snapshot,reason:"protected"},{name:snapshot.toUpperCase(),reason:"protected"}]);expect(existsSync(join(base,snapshot,"file"))).toBe(true);
  const actual=await realFleetCollectorsV1({root,environment:env}).overlays!({dryRun:false,signal:new AbortController().signal,report:()=>{},advance:()=>{}});expect(actual.items?.map(row=>row.path).sort()).toEqual(["lane-a"]);expect(existsSync(join(base,snapshot,"file"))).toBe(true);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("worker overlay custody protects held and unowned roots while retired roots can be collected",async()=>{
 const {cleanRemoteRootsV1,remoteOverlayClaimV1,remoteOverlayMarkV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),root=mkdtempSync(join(tmpdir(),"fleet-owner-"));
 try{
  const name="w-0123456789ab",path=join(root,name),unowned="w-111111111111";mkdirSync(path);mkdirSync(join(root,unowned));const release=await remoteOverlayClaimV1(root,name);expect(release).toBeDefined();remoteOverlayMarkV1(path);
  const held=await cleanRemoteRootsV1({base:root,checkout:"/elsewhere",stores:[],names:[name,unowned]});expect(held.removed).toEqual([]);expect(existsSync(path)).toBe(true);expect(existsSync(join(root,unowned))).toBe(true);
  release!();const preview=await cleanRemoteRootsV1({base:root,checkout:"/elsewhere",stores:[],names:[name,unowned],dryRun:true});expect(preview.removed).toEqual([name]);expect(existsSync(path)).toBe(true);
  const retired=await cleanRemoteRootsV1({base:root,checkout:"/elsewhere",stores:[],names:[name,unowned]});expect(retired.removed).toEqual([name]);expect(existsSync(path)).toBe(false);expect(existsSync(join(root,unowned))).toBe(true);
  const partial="w-222222222222",partialPath=join(root,partial),birth=await remoteOverlayClaimV1(root,partial);expect(birth).toBeDefined();remoteOverlayMarkV1(partialPath);mkdirSync(partialPath);writeFileSync(join(partialPath,"partial"),"x");birth!();const recovered=await cleanRemoteRootsV1({base:root,checkout:"/elsewhere",stores:[],names:[partial]});expect(recovered.removed).toEqual([partial]);expect(existsSync(partialPath)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("real overlay preview follows ownership and age vectors",async()=>{
 const {landOverlayBaseV1}=await import("../../🚉️land/🏠️overlay-base/🟦️.ts"),{remoteOverlayClaimV1,remoteOverlayMarkV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),db=new Database(":memory:"),root=mkdtempSync(join(tmpdir(),"fleet-age-")),env={SEMIO_LAND_CACHE:join(root,"land")},base=landOverlayBaseV1(root,env),releases:(()=>void)[]=[];
 try{
  const rows=JSON.parse(await Bun.file(join(import.meta.dir,"🧫️fixtures/overlay-lifetime.json")).text()) as {id:string;marked:boolean;held:boolean;ageHours:number;eligible:boolean}[];
  for(const row of rows){const name="w-"+row.id;mkdirSync(join(base,name),{recursive:true});if(row.marked)remoteOverlayMarkV1(join(base,name));if(row.held){const release=await remoteOverlayClaimV1(base,name);expect(release).toBeDefined();releases.push(release!);}const age=(Date.now()-row.ageHours*HOUR)/1000;utimesSync(join(base,name),age,age);const expected=(db.query("select ? and not ? and ?>=6 as eligible").get(row.marked,row.held,row.ageHours) as {eligible:number}).eligible===1;expect(row.eligible).toBe(expected);}
  const result=await realFleetCollectorsV1({root,environment:env}).overlays!({dryRun:true,signal:new AbortController().signal,report:()=>{},advance:()=>{}});expect(result.items?.map(row=>row.path)).toEqual(["w-retired-old"]);
 }finally{for(const release of releases)release();db.close();rmSync(root,{recursive:true,force:true});}
});

test("real worker holds its overlay through disposal",async()=>{
 const {landWorkerOverlayV1}=await import("../../🚉️land/👷️remote-worker/🟦️.ts"),{cleanRemoteRootsV1,remoteOverlayClaimV1}=await import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),root=mkdtempSync(join(tmpdir(),"fleet-real-worker-")),env={SEMIO_LAND_CACHE:join(root,"land")};
 try{
  const overlay=await landWorkerOverlayV1(root,env)({nonce:"0123456789ab0123456789ab",entries:[],read:async()=>new Uint8Array()}),base=dirname(overlay.directory),name=overlay.directory.slice(base.length+1);
  const held=await cleanRemoteRootsV1({base,checkout:root,stores:[],names:[name]});expect(held.removed).toEqual([]);expect(existsSync(overlay.directory)).toBe(true);overlay.dispose();overlay.dispose();expect(existsSync(overlay.directory)).toBe(false);
  let replacement:(()=>void)|undefined;for(let i=0;i<100&&!replacement;i++){replacement=await remoteOverlayClaimV1(base,name);if(!replacement)await Bun.sleep(10);}expect(replacement).toBeDefined();mkdirSync(overlay.directory);overlay.dispose();expect(existsSync(overlay.directory)).toBe(true);replacement!();
  const collision=join(base,"w-abcdefabcdef.remote-owned");writeFileSync(collision,"previous");await expect(landWorkerOverlayV1(root,env)({nonce:"abcdefabcdef0123456789ab",entries:[],read:async()=>new Uint8Array()})).rejects.toThrow();expect(await Bun.file(collision).text()).toBe("previous");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the unreferenced preview CLI is explicit, singular and read-only",()=>{
 for(const row of previewVectors){
  const args=["collect",...row.targets,`--what=${row.classes.join(",")}`,...row.dryRun?["--dry-run"]:[]];
  if(row.valid)expect(fleetCollectArgumentsV1(args),row.id).toMatchObject({kind:"request",classes:row.classes,dryRun:row.dryRun});
  else expect(()=>fleetCollectArgumentsV1(args),row.id).toThrow();
 }
 expect(fleetCollectArgumentsV1(["collect","g1-server"])).toMatchObject({classes:[...P.classes]});
});

test("the signed owner preview counts only eligible CAS blobs and preserves every object",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-unreferenced-")),db=new Database(":memory:");
 try{
  let now=Date.now()-CAS_POLICY_V1.minAgeMs-60_000;
  const host=createCasStoreV1({root,now:()=>now}),hashes=new Map<string,string>();
  for(const [index,row] of previewBlobs.blobs.entries()){
   const value=await host.put(new Uint8Array(row.bytes).fill(index+1));
   hashes.set(row.class,value.hash);
   utimesSync(host.objectPath(value.hash),new Date(now),new Date(now));
  }
  now=Date.now();
  await host.pin("collector-law",[hashes.get("pinned")!]);
  await host.lease([hashes.get("leased")!],60_000);
  utimesSync(host.objectPath(hashes.get("young")!),new Date(now),new Date(now));
  db.run("create table fixtures (kind text, bytes integer, eligible integer)");
  for(const row of previewBlobs.blobs)db.run("insert into fixtures values (?, ?, ?)",[row.class,row.bytes,+row.eligible]);
  const expected=db.query("select count(*) as objects, sum(bytes) as bytes from fixtures where kind='unreferenced'").get();
  const {io}=memory(),requester="g1-m14",origin="g1-server",lines:string[]=[];
  const request=createFleetCollectRequestV1({requester,target:origin,classes:[P.unreferencedPreviewClass],dryRun:true,nowMs:now});
  writeFleetCollectRequestV1(io,signingOf(requester),request,now);
  const pickup=createFleetCollectPickupV1({origin,io,signing:signingOf(origin),now:()=>now,busy:()=>null,
   collectors:cacheHostFleetCollectorsV1(root),report:()=>{}});
  expect(await pickup.tick()).toBe(1);
  const result=await readFleetCollectResultV1(io,signingOf(requester),request);
  const schema=JSON.parse(await Bun.file(SCHEMA).text());
  const ajv=new Ajv({strict:true});
  const validateRequest=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Request"});
  expect(validateRequest(request),JSON.stringify(validateRequest.errors)).toBe(true);
  for(const mutation of [{dryRun:false},{classes:[P.unreferencedPreviewClass,"content-store"]}]){
   expect(validateRequest({...request,...mutation})).toBe(false);
   expect(fleetCollectProblemV1("Request",{...request,...mutation})).toBeDefined();
  }
  const validateResult=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Result"});
  expect(validateResult(result),JSON.stringify(validateResult.errors)).toBe(true);
  expect(result?.classes[0]).toMatchObject({class:P.unreferencedPreviewClass,state:"dry-run",bytes:3,unreferencedPreview:expected});
  expect(await host.has([...hashes.values()])).toEqual([true,true,true,true]);
  const status=await runFleetCollectCliV1("/root",["collect","status",request.id,"--language=en"],{},line=>lines.push(line),{io,signing:signingOf(requester),machine:{originId:requester,storeRoot:undefined},now:()=>now});
  expect(status).toBe(0);
  expect(lines.join("\n")).toContain("Unreferenced blobs: 1");
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("the signed cache-host pickup plans only the served content store",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-cas-"));
 try{
  const host=createCasStoreV1({root:join(root,"served-cas")});
  const retained=await host.put(new Uint8Array([5,4,3]));
  await host.pin("collector-law",[retained.hash]);
  const {io}=memory(),requester="g1-m14",origin="g1-server";
  const request=createFleetCollectRequestV1({requester,target:origin,classes:vectors.cacheHost.map(row=>row.class),dryRun:true,nowMs:NOW});
  writeFleetCollectRequestV1(io,signingOf(requester),request,NOW);
  const pickup=createFleetCollectPickupV1({origin,io,signing:signingOf(origin),now:()=>NOW,busy:()=>null,
   collectors:cacheHostFleetCollectorsV1(host.root,join(root,"other-home")),report:()=>{}});
  expect(await pickup.tick()).toBe(1);
  const result=await readFleetCollectResultV1(io,signingOf(requester),request);
  const schema=JSON.parse(await Bun.file(SCHEMA).text());
  const validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Result"});
  expect(validate(result),JSON.stringify(validate.errors)).toBe(true);
  expect<unknown>(result?.classes.map(({class:name,state})=>({class:name,state}))).toEqual(vectors.cacheHost);
  expect(await host.has([retained.hash])).toEqual([true]);
  expect(existsSync(join(root,"other-home"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("cache maintenance refuses incomplete preview totals",()=>{
 const db=new Database(":memory:");
 try{
  for(const sample of [
   {status:"collected" as const,partial:true,dryRun:true,freedBytes:32},
   {status:"collected" as const,partial:false,dryRun:true,freedBytes:32},
   {status:"collected" as const,partial:true,dryRun:false,freedBytes:32},
   {status:"idle" as const,partial:false,dryRun:true,freedBytes:0},
  ]){
   const expected=db.query<{bytes:number},[number,number,number]>("select case when ? and ? then 0 else ? end as bytes")
    .get(+sample.dryRun,+sample.partial,sample.freedBytes)!;
   const outcome=casCollectionOutcomeV1(sample);
   expect(outcome.bytes).toBe(expected.bytes);
   const refused=db.query("select ? and ?").values(+sample.dryRun,+sample.partial)[0]?.[0];
   if(refused===1)expect(outcome.refusal?.code).toBe("cas-preview-incomplete");
   else expect(outcome.refusal?.code).toBeUndefined();
  }
 }finally{db.close();}
});

test("a signed incomplete cache preview cannot be reported as a successful estimate",async()=>{
 const w=world({collectors:{"content-store":async()=>casCollectionOutcomeV1({status:"collected",partial:true,dryRun:true,freedBytes:32})}});
 const request=w.send(["content-store"],{dryRun:true});
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const result=await w.answer(request);
 expect(result?.classes[0]).toMatchObject({class:"content-store",state:"refused",bytes:0,refusal:{code:"cas-preview-incomplete"}});
 const lines:string[]=[];
 const status=await runFleetCollectCliV1("/root",["collect","status",request.id,"--language=en"],{},line=>lines.push(line),{io:w.store.io,signing:signingOf("g1-server"),machine:{originId:"g1-server"} as never,now:()=>NOW});
 expect(status).toBe(1);
 expect(lines.join("\n")).toContain("did not finish its scan");
});

test("the cache host waits for the current collector before starting its signed dry run",async()=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-cas-lock-"));
 const entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const host=createCasStoreV1({root});
 const bytes=new Uint8Array([5,4,3]),retained={hash:createHash("sha256").update(bytes).digest("hex")},object=host.objectPath(retained.hash);
 mkdirSync(dirname(object),{recursive:true});writeFileSync(object,bytes);
 const holding=collectCasV1({root,policy:{...CAS_POLICY_V1,checkEvery:1,progressMs:0},dryRun:true,progress:async()=>{
  entered.resolve();await release.promise;
 }});
 let planned:ReturnType<FleetCollectCollectorV1>|undefined;
 try{
  await Promise.race([entered.promise,holding.then(result=>{throw Error(`Initial CAS collector ended before the progress barrier: ${JSON.stringify(result)}`);})]);
  expect(existsSync(join(root,"v1","gc.lock"))).toBe(true);
  planned=cacheHostFleetCollectorsV1(root)["content-store"]!({dryRun:true,signal:new AbortController().signal,advance:()=>{},report:()=>{}});
  const first=await Promise.race([planned.then(()=> "collected",()=> "failed"),new Promise(resolve=>setTimeout(resolve,35,"waiting"))]);
  expect(first).toBe("waiting");
  release.resolve();
  await expect(planned).resolves.toEqual({bytes:0});
  expect(await host.has([retained.hash])).toEqual([true]);
 }finally{
  release.resolve();await Promise.allSettled([holding,planned]);rmSync(root,{recursive:true,force:true});
 }
},12000);

test("the leaked-image decision table equals its fixture and an independent Python oracle on 3000 random facts",()=>{
 for(const row of vectors.decisions)expect(decideLeakedImageV1(row.facts as LeakedImageFactsV1),row.name).toEqual(row.expect as {action:"keep"|"remove";reason:never});
 expect(oracle({decisions:vectors.decisions.map(row=>row.facts)}).decisions).toEqual(vectors.decisions.map(row=>row.expect));
 let seed=20261129;const next=(count:number):number=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/65536)%count;};
 const edges=[0,1,599999,600000,600001,6*HOUR-1,6*HOUR,6*HOUR+1,48*HOUR];
 const facts:LeakedImageFactsV1[]=Array.from({length:3000},()=>({inside:next(8)!==0,declared:next(6)===0,mounted:([false,true,null] as const)[next(4)===3?2:next(2)],handles:next(5)===0?null:next(3),creator:(["alive","gone","none"] as const)[next(3)],ageMs:next(2)===0?edges[next(edges.length)]!:next(72*HOUR)}));
 const answered=oracle({decisions:facts}).decisions;
 facts.forEach((fact,at)=>expect(decideLeakedImageV1(fact),JSON.stringify(fact)).toEqual(answered[at] as never));
 expect(new Set(answered.map(row=>row.reason)).size).toBe(11);
});

test("the request state machine equals its fixture and the Python oracle; transitions never leave a final state",()=>{
 for(const row of vectors.states)expect(fleetCollectStateV1({expiresAtMs:row.expiresAtMs,nowMs:row.nowMs,...row.result===null?{}:{result:row.result as never}}),row.name).toBe(row.expect as never);
 expect(oracle({states:vectors.states}).states).toEqual(vectors.states.map(row=>row.expect));
 for(const row of vectors.transitions)expect(fleetCollectTransitionV1(row.from as never,row.to as never),`${row.from} to ${row.to}`).toBe(row.legal);
 expect(oracle({transitions:vectors.transitions}).transitions).toEqual(vectors.transitions.map(row=>row.legal));
});

const image=(root:string,path:string,hoursAgo:number,directory=false):string=>{
 const full=join(root,path);mkdirSync(dirname(full),{recursive:true});
 if(directory){mkdirSync(join(full,"bands"),{recursive:true});writeFileSync(join(full,"bands","0"),Buffer.alloc(2048,1));}else writeFileSync(full,Buffer.alloc(2048,1));
 const when=(NOW-hoursAgo*HOUR)/1000;
 if(directory){utimesSync(join(full,"bands","0"),when,when);utimesSync(join(full,"bands"),when,when);}
 utimesSync(full,when,when);return full;
};
const tree=()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"fleet-collect-"))),scratch=realpathSync(mkdtempSync(join(tmpdir(),"fleet-collect-scratch-")));
 const base=join(...P.leakedImages.ticketsDirectory,"🎆️26","🌙️11","☀️29","LANE");
 const make=(name:string,hours:number,directory=false)=>image(root,`${base}/🧰️scripts/${name}`,hours,directory);
 const made={old:make("old.sparseimage",7),young:make("young.dmg",1),mounted:make("mounted.dmg",7),held:make("held.dmg",7),alive:make("alive.dmg",7),gone:make("gone.dmg",0.3),bundle:make("bundle.sparsebundle",8,true),declaredByMarker:make("data/data.dmg",9),outside:image(scratch,"h197-udrw-32-abc/disk.sparseimage",9),cacheImage:image(root,".cache/b/r/fixed.dmg",90),skipped:image(root,`${base}/node_modules/pkg/x.vhdx`,90),scratch:image(root,".cache/scratch/61240-process-jHHe2l/h197-udrw-32-krZddG/i.dmg",7),cacheOld:image(root,".cache/f/old.img",9),partition:image(root,".cache/b/p/other.dmg",90)};
 writeFileSync(join(root,base,"🧰️scripts","data","image.json"),"{}");
 writeFileSync(made.alive+P.leakedImages.creatorSuffix,JSON.stringify({pid:111}));writeFileSync(made.gone+P.leakedImages.creatorSuffix,JSON.stringify({pid:222}));
 symlinkSync(made.old,join(root,base,"🧰️scripts","link.dmg"));
 writeFileSync(join(root,base,"🧰️scripts","notes.md"),"x");
 const holders:string[]=[],detached:string[]=[],detaching={ok:true},ports:LeakedImagePortsV1={now:()=>NOW,attached:async()=>new Map([[made.mounted,["/dev/disk9"]],[made.scratch,["/dev/disk10"]]]),detach:async (_image,devices)=>{if(detaching.ok)detached.push(...devices);return detaching.ok;},holders:async path=>{holders.push(path.split("/").pop()!);return path.endsWith("held.dmg")?1:0;},alive:pid=>pid===111,scratchRoots:()=>[scratch]};
 return{root,scratch,made,ports,holders,detached,detaching,cleanup:()=>{rmSync(root,{recursive:true,force:true});rmSync(scratch,{recursive:true,force:true});}};
};

test("the scan judges every image with the table, asks the attach table and the holders only when nothing earlier keeps it, and follows no link",async()=>{
 const world=tree();
 try{
  const scan=await scanLeakedImagesV1(world.root,world.ports),byName=new Map(scan.rows.map(row=>[row.path.split("/").pop()!,row]));
  const verdict=(name:string)=>`${byName.get(name)?.action}:${byName.get(name)?.reason}`;
  expect(scan.complete).toBe(true);
  expect([...byName.keys()].sort()).toEqual(["bundle.sparsebundle","data.dmg","disk.sparseimage","alive.dmg","gone.dmg","held.dmg","i.dmg","mounted.dmg","old.img","old.sparseimage","young.dmg"].sort());
  expect(scan.roots).toContain(".cache/scratch");expect(scan.roots).toContain(".cache/f");expect(scan.roots).not.toContain(".cache/b");expect(byName.get("i.dmg")?.devices).toEqual(["/dev/disk10"]);expect(byName.get("old.img")?.devices).toEqual([]);
  expect(verdict("old.sparseimage")).toBe("remove:foreign-aged");expect(verdict("gone.dmg")).toBe("remove:creator-gone");expect(verdict("bundle.sparsebundle")).toBe("remove:foreign-aged");expect(verdict("disk.sparseimage")).toBe("remove:foreign-aged");
  expect(verdict("young.dmg")).toBe("keep:young");expect(verdict("mounted.dmg")).toBe("remove:attached-foreign-aged");expect(verdict("i.dmg")).toBe("remove:attached-foreign-aged");expect(verdict("old.img")).toBe("remove:foreign-aged");expect(verdict("held.dmg")).toBe("keep:open-handle");expect(verdict("alive.dmg")).toBe("keep:creator-alive");expect(verdict("data.dmg")).toBe("keep:declared-cache-image");
  expect(world.holders).toContain("mounted.dmg");expect(world.holders).not.toContain("data.dmg");expect(world.holders).not.toContain("other.dmg");expect(world.holders).toContain("young.dmg");
  expect(byName.get("bundle.sparsebundle")?.bytes).toBeGreaterThan(0);
 }finally{world.cleanup();}
});

test("an unreadable attach table keeps every image; a budget that ends the walk says so",async()=>{
 const world=tree();
 try{
  const blind=await scanLeakedImagesV1(world.root,{...world.ports,attached:async()=>null}),reasons=new Set(blind.rows.map(row=>row.reason));
  expect(blind.rows.some(row=>row.action==="remove")).toBe(false);expect(reasons.has("attach-unknown")).toBe(true);expect(blind.attachKnown).toBe(false);
  expect((await scanLeakedImagesV1(world.root,world.ports,{entryBudget:3})).complete).toBe(false);
 }finally{world.cleanup();}
});

test("collecting leaked images: a dry run removes nothing, a real run removes exactly the released images and their creator records, a declared cache image survives",async()=>{
 const world=tree(),said:string[]=[],removed:string[]=[];
 try{
  const dry=await collectLeakedImagesV1(world.root,world.ports,{dryRun:true,report:line=>said.push(line),remove:async path=>{removed.push(path);}});
  expect(removed).toEqual([]);expect(dry.items?.map(item=>item.path.split("/").pop()).sort()).toEqual(["bundle.sparsebundle","disk.sparseimage","gone.dmg","i.dmg","mounted.dmg","old.img","old.sparseimage"]);
  expect(dry.bytes).toBeGreaterThan(8000);expect(said.every(line=>line.includes(" / "))).toBe(true);expect(said.some(line=>line.startsWith("Would remove"))).toBe(true);
  expect(dry.kept?.map(row=>row.reason).sort()).toEqual(["creator-alive","declared-cache-image","open-handle","young"]);
  expect(dry.keptItems?.map(item=>`${item.path.split("/").pop()}:${item.reason}`).sort()).toEqual(["alive.dmg:creator-alive","data.dmg:declared-cache-image","held.dmg:open-handle","young.dmg:young"]);expect(dry.keptItems?.every(item=>item.bytes>0)).toBe(true);expect(said.some(line=>line.startsWith("Looked for images in")&&line.includes(".cache/scratch"))).toBe(true);expect(world.detached).toEqual([]);
  const{rmSync:erase}=await import("node:fs"),real=await collectLeakedImagesV1(world.root,world.ports,{dryRun:false,remove:async path=>{erase(path,{recursive:true,force:true});}});
  expect(real.bytes).toBe(dry.bytes);
  expect(world.detached.sort()).toEqual(["/dev/disk10","/dev/disk9"]);
  for(const gone of["old","gone","bundle","outside","mounted","scratch","cacheOld"] as const)expect(existsSync(world.made[gone]),gone).toBe(false);
  for(const stays of["young","held","alive","declaredByMarker","cacheImage","skipped","partition"] as const)expect(existsSync(world.made[stays]),stays).toBe(true);
  expect(existsSync(world.made.gone+P.leakedImages.creatorSuffix)).toBe(false);expect(existsSync(world.made.alive+P.leakedImages.creatorSuffix)).toBe(true);
  const failing=await collectLeakedImagesV1(world.root,world.ports,{dryRun:false,remove:async()=>{throw Error("busy");}});
  expect(failing.bytes).toBe(0);
  const again=tree();
  try{
   again.detaching.ok=false;const removedAgain:string[]=[],stuck=await collectLeakedImagesV1(again.root,again.ports,{dryRun:false,remove:async path=>{removedAgain.push(path);}});
   expect(stuck.kept?.find(row=>row.reason==="detach-failed")?.count).toBe(2);expect(stuck.keptItems?.filter(item=>item.reason==="detach-failed").map(item=>item.path.split("/").pop()).sort()).toEqual(["i.dmg","mounted.dmg"]);
   expect(removedAgain.some(path=>path.endsWith("mounted.dmg")||path.endsWith("i.dmg"))).toBe(false);expect(existsSync(again.made.mounted)&&existsSync(again.made.scratch)).toBe(true);
  }finally{again.cleanup();}
 }finally{world.cleanup();}
});

const world=(options:{busy?:string|null;collectors?:Record<string,FleetCollectCollectorV1>}={})=>{
 const store=memory(),clock={at:NOW};
 store.io.write("g1-server","ready.json","{}");store.io.write("g1-m07","ready.json","{}");store.io.write("g1-m02","ready.json","{}");
 const said:string[]=[],freed:FleetCollectCollectorV1=async({dryRun})=>({bytes:dryRun?500:1000,kept:[{reason:"young",count:2,bytes:30}],items:[{path:"a.sparseimage",bytes:1000,reason:"foreign-aged"}]});
 const ports=(origin:string):FleetCollectWorkerPortsV1=>({origin,io:store.io,signing:signingOf(origin),now:()=>clock.at,busy:()=>options.busy??null,collectors:options.collectors??{"leaked-images":freed,overlays:freed,"ticket-output":freed},report:line=>said.push(line)});
 const send=(classes:readonly string[],extra:{dryRun?:boolean;target?:string}={})=>{
  const request=createFleetCollectRequestV1({requester:"g1-server",target:extra.target??"g1-m07",classes,dryRun:extra.dryRun===true,nowMs:clock.at});
  return writeFleetCollectRequestV1(store.io,signingOf("g1-server"),request,clock.at);
 };
 const answer=(request:{id:string;requester:string;target:string})=>readFleetCollectResultV1(store.io,signingOf("g1-server"),request);
 const state=async(request:{id:string;requester:string;target:string;expiresAtMs:number})=>{const result=await answer(request);return fleetCollectStateV1({expiresAtMs:request.expiresAtMs,nowMs:clock.at,...result===undefined?{}:{result}});};
 return{store,clock,said,ports,send,answer,state};
};

test("a request travels: requested, picked up, done with the bytes per class; the result is signed, verifies, and `last` is kept",async()=>{
 const w=world(),request=w.send(["leaked-images","overlays"]);
 expect(await w.state(request)).toBe("requested");expect(fleetCollectProblemV1("Envelope",JSON.parse(w.store.io.read("g1-server",fleetCollectNamesV1.request(request.id))!))).toBeUndefined();
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(1);
 const result=(await w.answer(request))!;
 expect(await w.state(request)).toBe("done");expect(result.bytes).toBe(2000);expect(result.classes.map(row=>row.state)).toEqual(["done","done"]);expect(result.classes[0]?.kept).toEqual([{reason:"young",count:2,bytes:30}]);
 expect(fleetCollectLastV1(w.store.io.read("g1-m07",P.lastName),NOW+90000)).toEqual({id:request.id,ageSeconds:90,state:"done",bytes:2000,dryRun:false});
 expect(w.said.some(line=>line.includes("Fleet collection")&&line.includes(" / "))).toBe(true);
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(0);
});

test("a dry run reports what would be freed; the worker answers only the requests addressed to it",async()=>{
 const w=world(),mine=w.send(["leaked-images"],{dryRun:true}),other=w.send(["leaked-images"],{target:"g1-m02"});
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const result=(await w.answer(mine))!;
 expect(result.dryRun).toBe(true);expect(result.classes[0]?.state).toBe("dry-run");expect(result.bytes).toBe(500);
 expect(await w.state(other)).toBe("requested");expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(other.id))).toBeUndefined();
});

test("a class the worker does not know is refused with a typed reason while the others run; all unknown refuses the request",async()=>{
 const w=world(),mixed=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW}),forged={...mixed,classes:["overlays","shell"]};
 writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),forged as never,NOW);
 const only={...mixed,id:"abcdefabcdef",classes:["shell","rm-rf"]};writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),only as never,NOW);
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const first=(await w.answer(mixed))!,second=(await w.answer(only))!;
 expect(first.state).toBe("done");expect(first.classes.map(row=>`${row.class}:${row.state}`)).toEqual(["overlays:done","shell:refused"]);expect(first.classes[1]?.refusal?.code).toBe("unknown-class");expect(first.classes[1]?.refusal?.de).toContain("keine Klasse");
 expect(second.state).toBe("refused");expect(second.refusal?.code).toBe("unknown-class");
 expect(()=>createFleetCollectRequestV1({requester:"a",target:"b",classes:["shell"],dryRun:false,nowMs:0})).toThrow("geschlossene Menge");
});

test("a forged request, a request of another worker's key and a busy worker are refused with typed reasons; an expired request is never run",async()=>{
 const w=world(),good=w.send(["overlays"]),forged=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW,id:"111111111111"});
 writeFleetCollectRequestV1(w.store.io,signingOf("g1-m02"),forged,NOW);
 const late=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW-2*P.expiryMilliseconds,id:"222222222222"});writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),late,NOW);
 const state=createFleetCollectWorkerStateV1();
 await pickUpFleetCollectV1(w.ports("g1-m07"),state);
 expect((await w.answer(forged))?.refusal?.code).toBe("bad-signature");expect((await w.answer(good))?.state).toBe("done");expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(late.id))).toBeUndefined();expect(await w.state(late)).toBe("expired");
 const busy=world({busy:"another collection"}),asked=busy.send(["overlays"]);
 await pickUpFleetCollectV1(busy.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const refused=(await busy.answer(asked))!;
 expect(refused.state).toBe("refused");expect(refused.refusal?.code).toBe("busy");expect(refused.refusal?.en).toContain("another collection");expect(refused.refusal?.de).toContain("Bereinigung");
});

test("a failing collector fails only its class; a withdrawn request ends as cancelled with what was done",async()=>{
 const breaking=world({collectors:{overlays:async()=>{throw Error("disk exploded");},"leaked-images":async()=>({bytes:7})}}),one=breaking.send(["overlays","leaked-images"]);
 await pickUpFleetCollectV1(breaking.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const done=(await breaking.answer(one))!;
 expect(done.classes.map(row=>row.state)).toEqual(["failed","done"]);expect(done.classes[0]?.refusal?.en).toContain("disk exploded");expect(done.bytes).toBe(7);
 const holder:{request?:{id:string}}={},cancel=world({collectors:{overlays:async()=>{cancel.store.io.remove("g1-server",fleetCollectNamesV1.request(holder.request!.id));return{bytes:3};},"leaked-images":async()=>({bytes:9})}});
 const request=cancel.send(["overlays","leaked-images"]);holder.request=request;
 await pickUpFleetCollectV1(cancel.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const result=(await cancel.answer(request))!;
 expect(result.state).toBe("cancelled");expect(result.classes.map(row=>row.class)).toEqual(["overlays"]);
});

test("genuine collection progress renews the signed running result without completing its class",async()=>{
 const oracle=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["elapsed","updated"],properties:{elapsed:{type:"integer",minimum:0},updated:{type:"integer",minimum:0}}});
 let afterFinish:()=>void=()=>{};
 const w=world({collectors:{"content-store":async({advance})=>{
  afterFinish=advance;
  for(const sample of vectors.activeProgress){
   expect(oracle(sample)).toBe(true);
   w.clock.at=NOW+sample.elapsed;
   advance();
   const row=await w.answer(request);
   expect(row?.updatedAtMs).toBe(NOW+sample.updated);
   expect(row?.progress).toEqual({done:0,total:1,current:"content-store"});
   expect(await w.state(request)).toBe("running");
  }
  return{bytes:7};
 }}});
 const request=w.send(["content-store"]);
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const finished=await w.answer(request);
 expect(finished?.state).toBe("done");
 expect(finished?.bytes).toBe(7);
 w.clock.at+=P.pollMilliseconds;
 afterFinish();
 expect(await w.answer(request)).toEqual(finished);
});

test("withdrawing a live collection reaches the active collector's cancellation signal",async()=>{
 const w=world({collectors:{"content-store":async({advance,signal})=>{
  w.store.io.remove(request.requester,fleetCollectNamesV1.request(request.id));
  advance();
  expect(signal.aborted).toBe(true);
  return{bytes:7};
 }}});
 const request=w.send(["content-store"]);
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const finished=await w.answer(request);
 expect(finished?.state).toBe("cancelled");
 expect(finished?.classes.map(row=>row.state)).toEqual(["cancelled"]);
});

test("an unavailable fleet store observation does not revoke the active collector",async()=>{
 const w=world({collectors:{"content-store":async({advance,signal})=>{
  advance();
  expect(signal.aborted).toBe(false);
  return{bytes:7};
 }}});
 const request=w.send(["content-store"]);
 const ports=w.ports("g1-m07");
 await pickUpFleetCollectV1({...ports,io:{...ports.io,present:()=>undefined}},createFleetCollectWorkerStateV1());
 expect((await w.answer(request))?.bytes).toBe(7);
});

test("the pickup is throttled to its poll interval and a worker never publishes after a final state",async()=>{
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),request=w.send(["overlays"]);
 expect(await pickup.tick()).toBe(1);expect(await w.state(request)).toBe("done");
 const second=w.send(["overlays"]);w.clock.at+=P.pollMilliseconds-1;expect(await pickup.tick()).toBe(0);expect(await w.state(second)).toBe("requested");
 w.clock.at+=1;expect(await pickup.tick()).toBe(1);expect(await w.state(second)).toBe("done");
 for(let at=0;at<P.keepResults+3;at++){w.send(["overlays"]);w.clock.at+=P.pollMilliseconds;await pickup.tick();}
 expect(w.store.io.files("g1-m07").filter(name=>name.startsWith(P.resultPrefix)).length).toBe(P.keepResults);
});

test("the pickup says that a request is running exactly while its collector runs, so the restart of the role can drain it",async()=>{
 let release:()=>void=()=>{};const gate=new Promise<void>(accept=>{release=accept;});
 const w=world({collectors:{overlays:async()=>{await gate;return{bytes:1};}}}),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),request=w.send(["overlays"]);
 expect(pickup.running()).toBe(false);
 const answered=pickup.tick();
 for(let spin=0;spin<50&&!pickup.running();spin++)await new Promise(accept=>setTimeout(accept,5));
 expect(pickup.running()).toBe(true);
 release();expect(await answered).toBe(1);expect(pickup.running()).toBe(false);expect(await w.state(request)).toBe("done");
});

test("a long collection never starves the pickup: the tick during it returns at once and leaves the next request for the following tick, which answers it",async()=>{
 let release:()=>void=()=>{};const gate=new Promise<void>(accept=>{release=accept;});let calls=0;
 const w=world({collectors:{overlays:async()=>{calls++;if(calls===1)await gate;return{bytes:1};}}}),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),first=w.send(["overlays"]);
 const running=pickup.tick();
 for(let spin=0;spin<50&&!pickup.running();spin++)await new Promise(accept=>setTimeout(accept,5));
 const second=w.send(["overlays"]);
 expect(await pickup.tick()).toBe(0);expect(await w.state(second)).toBe("requested");
 release();expect(await running).toBe(1);expect(await w.state(first)).toBe("done");
 w.clock.at+=P.pollMilliseconds;expect(await pickup.tick()).toBe(1);expect(await w.state(second)).toBe("done");
});

test("the requester waits within its declared bound: it finishes when the worker answers, times out when none does and withdraws on cancel",async()=>{
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),request=w.send(["leaked-images"]),updates:string[]=[];
 const sleep=async(milliseconds:number)=>{w.clock.at+=milliseconds;await pickup.tick();};
 const waited=await waitFleetCollectV1({io:w.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:request.id,expiresAtMs:request.expiresAtMs}],waitSeconds:60,now:()=>w.clock.at,sleep,onUpdate:row=>updates.push(row.state)});
 expect(waited.outcome).toBe("finished");expect(updates).toEqual(["requested","done"]);expect(waited.rows[0]?.result?.bytes).toBe(1000);
 const none=world(),lost=none.send(["overlays"]),idle=await waitFleetCollectV1({io:none.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:lost.id,expiresAtMs:lost.expiresAtMs}],waitSeconds:10,now:()=>none.clock.at,sleep:async milliseconds=>{none.clock.at+=milliseconds;}});
 expect(idle.outcome).toBe("timeout");expect(idle.rows[0]?.state).toBe("requested");expect(none.store.io.read("g1-server",fleetCollectNamesV1.request(lost.id))).toBeDefined();
 const gone=world(),aborted=new AbortController(),dropped=gone.send(["overlays"]),stopped=await waitFleetCollectV1({io:gone.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:dropped.id,expiresAtMs:dropped.expiresAtMs}],waitSeconds:600,now:()=>gone.clock.at,sleep:async()=>{aborted.abort();},signal:aborted.signal});
 expect(stopped.outcome).toBe("cancelled");expect(gone.store.io.read("g1-server",fleetCollectNamesV1.request(dropped.id))).toBeUndefined();
});

test("the command: arguments are closed, a request is written per worker and answered, --no-wait prints the ids, status reads the answer, texts come in both languages",async()=>{
 expect(fleetCollectArgumentsV1(["collect","g1-m07","--what=leaked-images","--dry-run"])).toEqual({kind:"request",targets:["g1-m07"],all:false,classes:["leaked-images"],dryRun:true,wait:true,waitSeconds:P.waitSeconds,json:false});
 expect(fleetCollectArgumentsV1(["collect","--all","--no-wait","--language=de"])).toMatchObject({all:true,classes:[...P.classes],wait:false});
 for(const bad of[["collect"],["collect","a","--all"],["collect","g1-m07","--what=shell"],["collect","g1-m07","--what="],["collect","g1-m07","--wait=0"],["collect","g1-m07","--no-wait","--wait=5"],["collect","g1-m07","--dry-run","--dry-run"],["collect","G1;rm"],["collect","status"],["collect","status","zzz"],["collect","g1-m07","--bogus"]])expect(()=>fleetCollectArgumentsV1(bad),bad.join(" ")).toThrow();
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),lines:string[]=[],ids=["aaaaaaaaaaaa","bbbbbbbbbbbb","cccccccccccc"];
 const ports={io:w.store.io,signing:signingOf("g1-server"),machine:{originId:"g1-server",storeRoot:"/store"},now:()=>w.clock.at,sleep:async(milliseconds:number)=>{w.clock.at+=milliseconds;await pickup.tick();},id:()=>ids.shift()!};
 const code=await runFleetCollectCliV1("/root",["collect","g1-m07","--what=leaked-images,overlays","--language","en"],{},line=>lines.push(line),ports);
 expect(code).toBe(0);expect(lines[0]).toContain("Asked g1-m07 to collect leaked-images, overlays");expect(lines.some(line=>line.includes("leaked-images freed, "))).toBe(true);expect(lines.at(-1)).toContain("freed in");
 const german:string[]=[];await runFleetCollectCliV1("/root",["collect","g1-m07","--what=overlays","--no-wait","--language","de"],{},line=>german.push(line),ports);
 expect(german[0]).toContain("gebeten");expect(german[1]).toContain("Anfrage bbbbbbbbbbbb");
 const status:string[]=[];expect(await runFleetCollectCliV1("/root",["collect","status","aaaaaaaaaaaa","--language","en"],{},line=>status.push(line),ports)).toBe(0);expect(status[0]).toContain("done");
 expect(await runFleetCollectCliV1("/root",["collect","status","bbbbbbbbbbbb","--language","en"],{},()=>{},ports)).toBe(2);
 await expect(runFleetCollectCliV1("/root",["collect","status","ffffffffffff","--language","en"],{},()=>{},ports)).rejects.toThrow("No request ffffffffffff");
 await expect(runFleetCollectCliV1("/root",["collect","nobody","--language","en"],{},()=>{},ports)).rejects.toThrow("not a worker");
 expect(readFleetCollectRequestV1(w.store.io,"g1-server","aaaaaaaaaaaa")?.classes).toEqual(["leaked-images","overlays"]);
});

test("the fleet collection CLI reports a failed class even when the worker is done",async()=>{
 using db=new Database(":memory:");
 for(const row of vectors.commandOutcomes){
  const w=world({collectors:{
   overlays:async()=>({bytes:0}),
   "content-store":async()=>{
    if(row.content==="failed")throw Error("Cache host CAS collector is busy");
    return row.content==="refused"?{bytes:0,refusal:{code:"fixture-refused",en:"refused",de:"abgelehnt"}}:{bytes:0};
   },
  }}),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),id="aaaaaaaaaaaa",result:string[]=[];
  const ports={io:w.store.io,signing:signingOf("g1-server"),machine:{originId:"g1-server",storeRoot:"/store"},now:()=>w.clock.at,sleep:async(milliseconds:number)=>{w.clock.at+=milliseconds;await pickup.tick();},id:()=>id};
  const values=["collect","g1-m07","--what=overlays,content-store","--json","--language=en",...(row.dryRun?["--dry-run"]:[])];
  const oracle=db.query("select case when ? = 'ok' then 0 else 1 end as code").get(row.content) as {code:number};
  expect(oracle.code,row.name).toBe(row.expectedExit);
  expect(await runFleetCollectCliV1("/root",values,{},line=>result.push(line),ports),row.name).toBe(oracle.code);
  expect(JSON.parse(result[0]!).requests[0].state).toBe("done");
  expect(await runFleetCollectCliV1("/root",["collect","status",id,"--json","--language=en"],{},()=>{},ports),row.name).toBe(oracle.code);
 }
});

test("the lines of an answer name the class, the bytes, what was kept and why, and a typed refusal, in both languages",()=>{
 const row={target:"g1-m07",id:"aaaaaaaaaaaa",state:"done" as const,result:{version:1 as const,kind:"collect-result" as const,id:"aaaaaaaaaaaa",requester:"g1-server",origin:"g1-m07",state:"done" as const,dryRun:true,startedAtMs:1,updatedAtMs:2,finishedAtMs:3000,durationMs:2000,bytes:56*2**30,progress:{done:2,total:2,current:null},classes:[{class:"leaked-images",state:"dry-run" as const,bytes:56*2**30,kept:[{reason:"young",count:3,bytes:3*2**30}],keptItems:[{path:".🧬semio/x/young.dmg",bytes:2**30,reason:"young"},{path:".cache/scratch/y/held.dmg",bytes:2**30,reason:"open-handle"}],items:[{path:".🧬semio/x/h197.sparseimage",bytes:56*2**30,reason:"attached-foreign-aged"}]},{class:"unit-cache",state:"refused" as const,bytes:0,kept:[],items:[],refusal:{code:"failed",en:"cannot tell",de:"kann nicht sagen"}}]}};
 const en=fleetCollectLinesV1("en",row).join("\n"),de=fleetCollectLinesV1("de",row).join("\n");
 expect(en).toContain("leaked-images would free, 56 GiB");expect(en).toContain("kept 3 (younger than its age limit), 3 GiB");expect(en).toContain("Kept .🧬semio/x/young.dmg: 1 GiB (younger than its age limit).");expect(en).toContain("Kept .cache/scratch/y/held.dmg: 1 GiB (a process holds it open).");expect(en).toContain("1 more kept items are not listed");expect(en).toContain("Would remove .🧬semio/x/h197.sparseimage: 56 GiB (attached, unchanged for longer than the age limit and nothing else holds it)");expect(en).toContain("refused, cannot tell");
 expect(de).toContain("würde freigeben");expect(de).toContain("behalten");expect(de).toContain("jünger als seine Altersgrenze");expect(de).toContain("angehängt, länger unverändert");expect(de).toContain("1 weitere behaltene Einträge");expect(de).toContain("abgelehnt, kann nicht sagen");
});

test("`repo fleet status` shows the last collection of a worker, its age and the bytes freed, in the detail and in the summary, both languages, and validates",()=>{
 const base=(corpus.cases as unknown as Array<{facts:Record<string,unknown>}>)[21]!.facts as unknown as FleetFactsV1&{workers:{rows:Array<Record<string,unknown>>}};
 const facts={...base,workers:{...base.workers,rows:base.workers.rows.map((row,at)=>at===0?{...row,liveness:"offline",collect:{id:"aaaaaaaaaaaa",ageSeconds:90,state:"done",bytes:5*2**30,dryRun:false}}:row)}} as unknown as FleetFactsV1;
 for(const language of["en","de"] as const){
  const report=summarizeFleetV1(facts,language);expect(validateFleetReportV1(report)).toEqual([]);
  const summary=summarizeFleetReportV1(report,20);expect(validateFleetSummaryV1(summary)).toEqual([]);
  const detail=formatFleetReportV1(language,report,20).join("\n"),brief=formatFleetSummaryV1(language,summary).join("\n");
  expect(detail).toContain(language==="en"?"freed 5 GiB":"5 GiB freigegeben");expect(brief).toContain(language==="en"?"last collection":"letzte Bereinigung");
 }
 expect(fleetCollectLastV1("not json",NOW)).toBeNull();expect(fleetCollectLastV1(undefined,NOW)).toBeNull();
});

test("the attach table of the machine, the loop devices and the holders of an image equal the independent Python oracle on the fixture texts",()=>{
 const asked=oracle({plists:vectors.plists.map(row=>row.text),losetups:vectors.losetups.map(row=>row.text),lsofs:vectors.lsofs}) as unknown as{plists:Record<string,string[]>[];losetups:Record<string,string[]>[];lsofs:number[]};
 const flat=(map:ReadonlyMap<string,readonly string[]>)=>Object.fromEntries(map);
 vectors.plists.forEach((row,at)=>expect(flat(attachedImagesFromPlistV1(row.text)),row.name).toEqual(asked.plists[at]!));
 vectors.losetups.forEach((row,at)=>expect(flat(attachedImagesFromLosetupV1(row.text)),row.name).toEqual(asked.losetups[at]!));
 vectors.lsofs.forEach((row,at)=>expect(imageHoldersFromLsofV1(row.text,row.self),row.name).toBe(asked.lsofs[at]!));
 expect(flat(attachedImagesFromPlistV1(vectors.plists[0]!.text))["/w/.cache/b/l/fixed.dmg"]).toEqual(["/dev/disk4"]);
 expect(flat(attachedImagesFromPlistV1(vectors.plists[1]!.text))).toEqual({"/tmp/h197-udrw-32-krZddG & co/i.dmg":["/dev/disk40"],"/tmp/nodisk.sparseimage":[],"/tmp/slices-only.dmg":["/dev/disk50"]});
 expect(vectors.lsofs.map(row=>imageHoldersFromLsofV1(row.text,row.self))).toEqual([1,0,2,0]);
});

test("every kept item travels with its size and reason, at most the declared maximum, and an overlong path or reason is cut so the signed record always validates",async()=>{
 const many=Array.from({length:P.maximumKeptItems+30},(_,at)=>({path:`p${at}`,bytes:at,reason:"young"}));
 const w=world({collectors:{"ticket-output":async()=>({bytes:0,kept:[{reason:"young",count:many.length+1,bytes:1}],keptItems:[{path:"x".repeat(400),bytes:5.7,reason:"r".repeat(80)},...many]})}}),request=w.send(["ticket-output"]);
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(1);
 const result=(await w.answer(request))!,row=result.classes[0]!;
 expect(result.state).toBe("done");expect(row.keptItems).toHaveLength(P.maximumKeptItems);
 expect(row.keptItems?.[0]).toEqual({path:"x".repeat(300),bytes:5,reason:"r".repeat(60)});expect(row.keptItems?.[1]).toEqual({path:"p0",bytes:0,reason:"young"});
 expect(fleetCollectProblemV1("Result",result)).toBeUndefined();expect(fleetCollectProblemV1("Result",{...result,classes:[{...row,keptItems:[{path:"p",bytes:1}]}]})).toBeDefined();
});


test("pickup owner observations are signed, request-bound and never assert a terminal or exclusive owner",async()=>{
 const {io,dir}=memory(),requester="g1-m14",origin="g1-server",request=createFleetCollectRequestV1({requester,target:origin,classes:["content-store"],dryRun:true,nowMs:NOW});
 const atomic={...io,writeNew:(who:string,name:string,text:string)=>{if(dir(who).has(name))return false;dir(who).set(name,text);return true;}};
 writeFleetCollectRequestV1(atomic,signingOf(requester),request,NOW);
 const pickup=createFleetCollectPickupV1({origin,io:atomic,signing:signingOf(origin),now:()=>NOW,busy:()=>null,ownerIdentity:()=>({pid:42,startMs:NOW-1000}),collectors:{"content-store":async()=>({bytes:0})},report:()=>{}});
 expect(await pickup.tick()).toBe(1);
 const observation=await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),request);
 expect<string>(observation.state).toBe(ownerVectors.oneValid);expect(observation.owners).toHaveLength(1);expect(observation.owners[0].pid).toBe(42);expect(observation.owners[0].startMs).toBe(NOW-1000);
 const schema=JSON.parse(await Bun.file(SCHEMA).text()),validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PickupOwner"});
 expect(validate(observation.owners[0]),JSON.stringify(validate.errors)).toBe(true);
 expect<string>((await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),{...request,createdAtMs:request.createdAtMs+1})).state).toBe(ownerVectors.wrongRequest);
 const name=atomic.files(origin).find(x=>x.startsWith("collect-owner-"))!,original=atomic.read(origin,name)!;
 const lines:string[]=[];await runFleetCollectCliV1("/root",["collect","status",request.id,"--json","--language","en"],{},line=>lines.push(line),{io:atomic,signing:signingOf(requester),machine:{originId:requester} as never,now:()=>NOW});expect(JSON.parse(lines[0]).ownerObservation.state).toBe(ownerVectors.oneValid);
 const first=JSON.parse(original),owner={...first.owner,nonce:"f".repeat(32)},canonical=JSON.stringify(owner,Object.keys(owner).sort()),signature=signingOf(origin).sign(P.resultRole,P.ownerLabel,canonical)!.signature;
 const second=`collect-owner-${request.id}-${owner.nonce}.json`;atomic.write(origin,second,JSON.stringify({owner,signature}));
 expect<string>((await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),request)).state).toBe(ownerVectors.twoValid);atomic.remove(origin,second);

 atomic.write(origin,name,original.replace("\"pid\":42","\"pid\":43"));
 expect<string>((await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),request)).state).toBe(ownerVectors.tampered);
 atomic.remove(origin,name);expect<string>((await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),request)).state).toBe(ownerVectors.unknown);
});


test("stopping a pickup waits for its signed cancellation",async()=>{
 const {io}=memory(),requester="g1-m14",origin="g1-server";
 const request=createFleetCollectRequestV1({requester,target:origin,classes:["content-store"],dryRun:true,nowMs:NOW});
 writeFleetCollectRequestV1(io,signingOf(requester),request,NOW);
 const entered=Promise.withResolvers<AbortSignal>(),release=Promise.withResolvers<void>();
 const pickup=createFleetCollectPickupV1({origin,io,signing:signingOf(origin),now:()=>NOW,busy:()=>null,
  collectors:{"content-store":async({signal})=>{entered.resolve(signal);await release.promise;signal.throwIfAborted();return {bytes:0};}},report:()=>{}});
 const processing=pickup.tick();
 try{
  const signal=await entered.promise,stopping=pickup.stop();
  expect(signal.aborted).toBe(true);
  expect((await readFleetCollectResultV1(io,signingOf(requester),request))?.state).toBe("running");
  release.resolve();
  await stopping;
  const result=await readFleetCollectResultV1(io,signingOf(requester),request);
  expect(result).toMatchObject({state:"cancelled",finishedAtMs:NOW,classes:[{class:"content-store",state:"cancelled",bytes:0}]});
  const schema=JSON.parse(await Bun.file(SCHEMA).text()),validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Result"});
  expect(validate(result),JSON.stringify(validate.errors)).toBe(true);
  expect(await pickup.tick()).toBe(0);
 }finally{release.resolve();await processing;}
});


test("pickup observation failure preserves the independently signed result",async()=>{
 const {io}=memory(),requester="g1-m14",origin="g1-server",request=createFleetCollectRequestV1({requester,target:origin,classes:["content-store"],dryRun:true,nowMs:NOW});
 const atomic={...io,writeNew:()=>{throw Error("unavailable");}};writeFleetCollectRequestV1(atomic,signingOf(requester),request,NOW);
 const pickup=createFleetCollectPickupV1({origin,io:atomic,signing:signingOf(origin),now:()=>NOW,busy:()=>null,ownerIdentity:()=>({pid:42,startMs:NOW-1000}),collectors:{"content-store":async()=>({bytes:0})},report:()=>{}});
 expect(await pickup.tick()).toBe(1);expect<string>((await readFleetCollectPickupOwnersV1(atomic,signingOf(requester),request)).state).toBe(ownerVectors.unknown);expect((await readFleetCollectResultV1(atomic,signingOf(requester),request))?.state).toBe("done");
});


test("CAS lock evidence survives the signed failed class result",async()=>{
 const {casCollectionOutcomeV1}=await import("../🔌️real/🟦️.ts");
 const schema=JSON.parse(await Bun.file(SCHEMA).text()),validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/ResultEnvelope"});
 for(const vector of lockVectors.cases){
  const w=world({collectors:{"content-store":async()=>casCollectionOutcomeV1({status:"locked",freedBytes:0,partial:false,dryRun:true,lockedBy:vector.holder??undefined})}}),request=w.send(["content-store"],{dryRun:true});
  await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
  const name=fleetCollectNamesV1.result(request.id),text=w.store.io.read("g1-m07",name)!,envelope=JSON.parse(text),result=await w.answer(request);
  expect(validate(envelope),JSON.stringify(validate.errors)).toBe(true);
  expect(result?.classes[0]).toMatchObject({class:"content-store",state:"failed",bytes:0,casLock:vector.expected,refusal:{code:"failed"}});
  expect<unknown>(result?.classes[0]?.casLock).toEqual(vector.expected);
  for(const change of [
   (row:any)=>{row.casLock={state:"observed",pid:0,beatMs:1};},
   (row:any)=>{row.casLock={state:"observed",pid:42,beatMs:1,role:"/private/path"};},
   (row:any)=>{row.class="unit-cache";},
   (row:any)=>{row.state="done";},
   (row:any)=>{row.items=[{path:"item",bytes:1,reason:"kept",casLock:vector.expected}];},
  ]){const invalid=structuredClone(envelope);change(invalid.result.classes[0]);expect(validate(invalid),vector.name).toBe(false);expect(fleetCollectProblemV1("Result",invalid.result),vector.name).toBeDefined();}
  const display={target:"g1-m07",id:request.id,state:"done" as const,result:result!};
  for(const language of ["en","de"] as const){const expected=vector.expected.state==="observed"?String(vector.expected.pid):language==="en"?"could not be observed":"nicht beobachtet werden";expect(fleetCollectLinesV1(language,display).join("\n")).toContain(expected);const lines:string[]=[];const code=await runFleetCollectCliV1("/root",["collect","status",request.id,"--language="+language],{},line=>lines.push(line),{io:w.store.io,signing:signingOf("g1-server"),machine:{originId:"g1-server"} as never,now:()=>NOW});expect(code).toBe(1);expect(lines.join("\n")).toContain(expected);}

  const role=vector.expected.role;
  if(typeof role==="string")for(const language of ["en","de"] as const)expect(fleetCollectLinesV1(language,display).join("\n")).toContain(role);
  envelope.result.classes[0].casLock={state:"unknown"};if(vector.expected.state==="observed"){w.store.io.write("g1-m07",name,JSON.stringify(envelope));expect(await w.answer(request)).toBeUndefined();}
 }
 expect(casCollectionOutcomeV1({status:"idle",freedBytes:12,partial:false,dryRun:true})).toEqual({bytes:12});
});

test("a request whose requester the store does not register yet is left for the next pickup, not refused for good",async()=>{
 const w=world(),asked=w.send(["overlays"]),unknown:FleetCollectSigningV1={...signingOf("g1-m07"),verify:async()=>undefined};
 await pickUpFleetCollectV1({...w.ports("g1-m07"),signing:unknown},createFleetCollectWorkerStateV1());
 expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(asked.id))).toBeUndefined();
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 expect((await w.answer(asked))?.state).toBe("done");
});

test("one process looks again at a request it could not decide yet: unregistered requester, restart drain and a half-written record are retried by the same state until the request expires",async()=>{
 const w=world(),asked=w.send(["overlays"]),good=signingOf("g1-m07"),state=createFleetCollectWorkerStateV1();
 let registered=false,draining=true,visible=false;
 const gate:FleetCollectSigningV1={...good,verify:async(...args)=>registered?good.verify(...args):undefined};
 const ports={...w.ports("g1-m07"),signing:gate,draining:()=>draining,io:{...w.ports("g1-m07").io,read:(origin:string,name:string)=>origin==="g1-server"&&name.startsWith(P.requestPrefix)&&!visible?'{"request":':w.store.io.read(origin,name)}};
 expect(await pickUpFleetCollectV1(ports,state)).toBe(0);visible=true;
 expect(await pickUpFleetCollectV1(ports,state)).toBe(0);draining=false;
 expect(await pickUpFleetCollectV1(ports,state)).toBe(0);expect(state.handled.size).toBe(0);
 registered=true;
 expect(await pickUpFleetCollectV1(ports,state)).toBe(1);
 expect((await w.answer(asked))?.state).toBe("done");expect(state.waiting.size).toBe(0);
 expect(await pickUpFleetCollectV1(ports,state)).toBe(0);
});

test("a request that stays undecidable is given up after one request lifetime so the pickup does not reread it for ever",async()=>{
 const w=world(),asked=w.send(["overlays"]);let now=NOW;
 const ports={...w.ports("g1-m07"),now:()=>now,signing:{...signingOf("g1-m07"),verify:async()=>undefined}},state=createFleetCollectWorkerStateV1();
 expect(await pickUpFleetCollectV1(ports,state)).toBe(0);expect(state.waiting.size).toBeGreaterThan(0);
 now+=P.expiryMilliseconds;expect(await pickUpFleetCollectV1(ports,state)).toBe(0);expect(state.waiting.size).toBe(0);expect(state.handled.size).toBeGreaterThan(0);
 expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(asked.id))).toBeUndefined();
});

test("a request that arrives while the role restarts is left for the next process, never refused for good",async()=>{
 const w=world(),asked=w.send(["overlays"]);
 await pickUpFleetCollectV1({...w.ports("g1-m07"),draining:()=>true},createFleetCollectWorkerStateV1());
 expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(asked.id))).toBeUndefined();
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 expect((await w.answer(asked))?.state).toBe("done");
});

test("a worker below its disk floor collects its cache images on its own, once per cooldown, never while busy, draining or above the floor",async()=>{
 let free=10*1024**3;const floor=P.cacheImages.floorBytes,ran:string[]=[];
 const w=world({collectors:{"cache-images":async({dryRun})=>{ran.push(dryRun?"dry":"run");free+=20*1024**3;return{bytes:20*1024**3};}}});
 const flags={busy:null as string|null,draining:false};
 const ports={...w.ports("g1-m07"),busy:()=>flags.busy,draining:()=>flags.draining,pressure:()=>({freeBytes:free,floorBytes:floor})},state=createFleetCollectWorkerStateV1();
 flags.busy="build";expect(await relieveFleetCollectPressureV1(ports,state)).toBe(0);
 flags.busy=null;flags.draining=true;expect(await relieveFleetCollectPressureV1(ports,state)).toBe(0);
 flags.draining=false;expect(await pickUpFleetCollectV1(ports,state)).toBe(1);expect(ran).toEqual(["run"]);
 expect(fleetCollectLastV1(w.store.io.read("g1-m07",P.lastName),NOW)?.state).toBe("done");
 expect(w.said.some(line=>line.includes("Disk pressure")&&line.includes(" / ")&&line.includes("Platzdruck"))).toBe(true);
 free=1*1024**3;expect(await relieveFleetCollectPressureV1(ports,state)).toBe(0);
 w.clock.at+=P.pressure.cooldownMilliseconds;expect(await relieveFleetCollectPressureV1(ports,state)).toBe(1);expect(ran).toEqual(["run","run"]);
 w.clock.at+=P.pressure.cooldownMilliseconds;free=floor;expect(await relieveFleetCollectPressureV1(ports,state)).toBe(0);expect(ran.length).toBe(2);
 const quiet={...w.ports("g1-m02")};expect(await relieveFleetCollectPressureV1(quiet,createFleetCollectWorkerStateV1())).toBe(0);
});

test("the collection floor of a worker equals the disk-low finding of `repo fleet status`",()=>{
 expect(P.cacheImages.floorBytes).toBe(findingsSchema.definitions.Policy.const.findings.workerDiskLowBytes);
 expect(P.pressure.classes.every(name=>(FLEET_COLLECT_CLASSES_V1 as readonly string[]).includes(name))).toBe(true);
});
