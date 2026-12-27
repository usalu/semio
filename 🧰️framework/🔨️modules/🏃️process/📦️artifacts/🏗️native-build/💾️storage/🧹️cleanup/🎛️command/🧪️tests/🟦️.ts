import{nativeOperationModelV1}from"../../🧪️tests/🧩️model/fixture.ts";
import {testScratchRootV1} from "../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{mkdir,mkdtemp,rm}from"node:fs/promises";
import{join,resolve}from"node:path";
import{existsSync}from"node:fs";
import schema from"../🧬️schema/🔣️.json";
import corpus from"./🔣️.json";
import{validateJsonSchemaSubset}from"@semio-tech/schema-validator-ts";
const root=testScratchRootV1("cleanup-command");
test.skipIf(process.platform!=="darwin")("existing native image admission waits for the SQLite directory gate",async()=>{
 const leases=await import("../../../../../../🔒️leases/🟦️.ts"),issuer=await import("../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),native=await import("../🟦️.ts");
 await mkdir(root,{recursive:true});const directory=await mkdtemp(join(root,"admission-")),image=join(directory,"image"),resource="native-fixed-image:"+image;
 try{await expect(issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"test:native-gate",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"native:gate",5000),options={directory,resource,mode:"shared" as const,signal:control.signal,control};
  (await leases.acquireResourceLease(options)).release();
  const gate=new Database(leases.resourceLeasePathV1(directory,"resource-directory-admission:v1"));
  gate.exec("PRAGMA busy_timeout=0;BEGIN EXCLUSIVE");const release=setTimeout(()=>gate.exec("ROLLBACK"),150);
  try{
   await native.openPersistentNativeExistingImageV1({directory:image,leaseDirectory:directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control},"mounted");
  }finally{clearTimeout(release);gate.close(true);}
 })).rejects.toMatchObject({key:"native-build.storage.existing-native-image-absent"});}finally{await rm(directory,{recursive:true,force:true});}
});
test.skipIf(process.platform!=="darwin")("existing native image admission does not wait for an image holder",async()=>{
 const leases=await import("../../../../../../🔒️leases/🟦️.ts"),issuer=await import("../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),native=await import("../🟦️.ts");
 await mkdir(root,{recursive:true});const directory=await mkdtemp(join(root,"holder-")),image=join(directory,"image"),resource="native-fixed-image:"+image;
 try{const failure=await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"test:native-holder",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
  const control=issuer.createIssuedResourceControlV1(original,"native:holder",5000);
  (await leases.acquireResourceLease({directory,resource,mode:"shared",signal:control.signal,control})).release();
  const holder=new Database(leases.resourceLeasePathV1(directory,resource));holder.exec("PRAGMA busy_timeout=0;BEGIN EXCLUSIVE");
  try{await native.openPersistentNativeExistingImageV1({directory:image,leaseDirectory:directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control},"mounted");}
  finally{holder.exec("ROLLBACK");holder.close(true);}
 }).catch(error=>error);expect(failure).toMatchObject({code:"SEMIO_LEASE_TIMEOUT",resource});expect(failure.waitedMilliseconds).toBeLessThan(1000);}finally{await rm(directory,{recursive:true,force:true});}
});
test("neutral native cleanup command policy agrees with independent SQLite and Ajv",async()=>{const api=await import("../../📋️state/🟦️.ts")as Record<string,unknown>,fn=api.nativeImageCleanupActionV1;expect(typeof fn).toBe("function");const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.definitions.Evidence);try{for(const row of corpus.cases){expect(Boolean(validate(row.input))).toBe(true);expect(validateJsonSchemaSubset(schema.definitions.Evidence,row.input).length).toBe(0);const x=row.input,oracle=db.query("select case when ?1<>'darwin' then 'refuse-platform' when ?2>0 then 'join-accepted' when ?3='body' then 'stop-body' when ?4='none' then 'settled-no-effects' when ?4<>'exact' then 'retain-unresolved' when ?5=1 then case when ?6='exact-active' and ?7>0 and ?8=0 then 'persistent-transfer' else 'retain-unresolved' end when ?7=0 then 'observe' when ?8=1 and ?7=1 then 'verify-inactive' when ?6='inactive' then 'remove-created' when ?6='exact-active' and ?8=0 and ?7=1 then 'deactivate' else 'retain-unresolved' end action").get(x.platform,x.pending,x.phase,x.creator,Number(x.persistent),x.mapping,x.observations,x.deactivations)as{action:string};expect(oracle.action).toBe(row.expected);expect((fn as (x:unknown)=>string)(row.input)).toBe(oracle.action);}}finally{db.close();}});
test("neutral native cleanup retained EX requires exact accepted token and preserves real SQLite exclusion",async()=>{const leases=await import("../../../../../../🔒️leases/🟦️.ts"),api=leases as unknown as Record<string,unknown>,check=api.requireAcceptedPhysicalCleanupWriterProofV1;expect(typeof check).toBe("function");const issuer=await import("../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts");await mkdir(root,{recursive:true});const directory=await mkdtemp(join(root,"cleanup-proof-"));let late:(()=>void)|undefined;try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"cleanup:command-law",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{const control=issuer.createIssuedResourceControlV1(original,"native:cleanup-proof",20000),resource="native-fixed-image:"+join(directory,"image");await issuer.withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource,reserveMilliseconds:5000},async(token,body)=>{const lease=await leases.acquireResourceLease({directory,resource,mode:"exclusive",control:body,signal:body.signal}),proof=leases.captureResourceLeaseWriterProofV1(lease,directory,resource,body),binding={directory,resource,path:leases.resourceLeasePathV1(directory,resource)},verify=()=> (check as Function)(proof,binding,body,token),database=new Database(binding.path);try{late=verify;database.exec("pragma busy_timeout=0");expect(()=>database.exec("begin exclusive")).toThrow();expect(verify).toThrow();const native=await import("../🟦️.ts"),model=await nativeOperationModelV1(),owner=model.createModelOwnerV1({directory:join(directory,"image"),leaseDirectory:directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control,bodyControl:body,creatorControl:body,cleanup:token,proof});expect(existsSync(join(directory,"image"))).toBe(false);expect(()=>native.captureAcceptedNativeImageCleanupCommandV1({}as never)).toThrow();await issuer.beginAcceptedPhysicalCleanupV1(token);await model.stopNativeImageBodyV1(owner);expect(()=>native.nextNativeImageCleanupCommandV1({...owner}as never)).toThrow();const settlement=model.settleModelV1(owner);expect(model.settleModelV1(owner)).toBe(settlement);await settlement;expect(existsSync(join(directory,"image"))).toBe(false);expect(verify).not.toThrow();expect(()=>leases.requireResourceLeaseWriterProofV1(proof,binding,body)).toThrow();expect(()=> (check as Function)({...proof},binding,body,token)).toThrow();expect(()=> (check as Function)(proof,{...binding,resource:resource+"x"},body,token)).toThrow();expect(()=> (check as Function)(proof,binding,control,token)).toThrow();expect(()=> (check as Function)(proof,binding,body,{...token})).toThrow();lease.release();expect(verify).toThrow();database.exec("begin exclusive");database.exec("rollback");}finally{database.close();lease.release();}});});expect(late).toBeDefined();expect(late!).toThrow();}finally{await rm(directory,{recursive:true,force:true});}});

test("neutral native cleanup copied evidence and impossible command budgets refuse without effects",async()=>{const api=await import("../../📋️state/🟦️.ts"),base=corpus.cases[0]!.input;for(const value of[{...base,program:"hdiutil"},{...base,pending:33},{...base,observations:3},{...base,deactivations:2},{...base,platform:"android"},{...base,creator:"path-only"}])expect(()=>api.nativeImageCleanupActionV1(value)).toThrow();});

test("canceled native cleanup retains actual EX and token without reviving its Original",async()=>{const leases=await import("../../../../../../🔒️leases/🟦️.ts"),issuer=await import("../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),controller=new AbortController(),reason=Error("genuine Native body canceled");await mkdir(root,{recursive:true});const directory=await mkdtemp(join(root,"cleanup-cancel-"));let failed=false,failure:unknown,held=false,checked=false,free=false;try{try{await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"cleanup:command-law",maximumElapsedMilliseconds:0},{},Date.now()),async original=>issuer.withScriptInvocationSignalV1(original,controller.signal,async alias=>{const control=issuer.createIssuedResourceControlV1(alias,"native:cleanup-cancel",20000),resource="native-fixed-image:"+join(directory,"image");await issuer.withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource,reserveMilliseconds:5000},async(token,body)=>{const lease=await leases.acquireResourceLease({directory,resource,mode:"exclusive",control:body,signal:body.signal}),proof=leases.captureResourceLeaseWriterProofV1(lease,directory,resource,body),binding={directory,resource,path:leases.resourceLeasePathV1(directory,resource)},database=new Database(binding.path);try{database.exec("pragma busy_timeout=0");controller.abort(reason);await issuer.beginAcceptedPhysicalCleanupV1(token);expect(()=>leases.requireResourceLeaseWriterProofV1(proof,binding,body)).toThrow();expect(()=>leases.requireAcceptedPhysicalCleanupWriterProofV1(proof,binding,body,token)).not.toThrow();checked=true;try{database.exec("begin exclusive");}catch{held=true;}lease.release();database.exec("begin exclusive");database.exec("rollback");free=true;}finally{database.close();lease.release();}});}));}catch(error){failed=true;failure=error;}const contains=(value:unknown,depth=0):boolean=>Object.is(value,reason)||depth<8&&value instanceof AggregateError&&value.errors.some(error=>contains(error,depth+1));expect(failed).toBe(true);expect(contains(failure)).toBe(true);expect(checked).toBe(true);expect(held).toBe(true);expect(free).toBe(true);}finally{await rm(directory,{recursive:true,force:true});}});

test("a verification fails over a sibling's retirement only: the retry law agrees with an independent Python classification and bounds the attempts",async()=>{
 const api=await import("../🟦️.ts"),protocol=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const,rows=corpus.concurrentChange;
 const model=`import json,re,sys
patterns,rows=json.loads(sys.argv[1]),json.loads(sys.argv[2])
print(json.dumps({r["id"]:(r["code"]=="ENOENT" or any(re.search(p,r["message"]) for p in patterns)) for r in rows}))`,run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(protocol.concurrentChangePatterns),JSON.stringify(rows)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);const independent=JSON.parse(run.stdout.toString());
 for(const row of rows){const error=Object.assign(Error(row.message),row.code===null?{}:{code:row.code});expect(api.concurrentChildChangeV1(error),row.id).toBe(row.transient);expect(independent[row.id],row.id).toBe(row.transient);}
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined} as never,pauses:number[]=[],calls:Array<[boolean,boolean]>=[];
 await api.retryConcurrentChildChangeV1(async(fresh,final)=>{calls.push([fresh,final]);if(calls.length<3)throw Object.assign(Error("gone"),{code:"ENOENT"});},control,async ms=>{pauses.push(ms);});
 expect(calls).toEqual([[false,false],[true,false],[true,false]]);expect(pauses).toEqual([250,500]);
 const last:Array<[boolean,boolean]>=[];let thrown:unknown;try{await api.retryConcurrentChildChangeV1(async(fresh,final)=>{last.push([fresh,final]);throw Object.assign(Error("gone"),{code:"ENOENT"});},control,async()=>undefined);}catch(error){thrown=error;}
 expect(last.length).toBe(protocol.concurrentChangeAttempts);expect(last.at(-1)).toEqual([true,true]);expect(last.slice(0,-1).every(row=>row[1]===false)).toBe(true);expect((thrown as {code:string}).code).toBe("ENOENT");
 const once:number[]=[];try{await api.retryConcurrentChildChangeV1(async()=>{once.push(1);throw Error("Actual parent-funded persistent child required");},control,async()=>undefined);}catch{}
 expect(once.length).toBe(1);
});


test("an attached image that is no funded child (a test sandbox, another ticket's sparse image) is never a roster failure, a funded child keeps its shape; the classification agrees with an independent Python replay",async()=>{
 const api=await import("../🟦️.ts"),notice=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const.unfundedNotice;
 const rows=[
  {id:"funded",root:"/c/b/n/m/ab/native/m",image:"/c/b/n/m/ab/native/fixed.dmg",unfunded:false},
  {id:"sandbox-image",root:"/c/b/n/m/ab/native/m",image:"/c/test-sandbox/r1/.cache/b/n/m/fixed.dmg",unfunded:true},
  {id:"sandbox-mount",root:"/c/b/n/m/test-sandbox/r1/.cache/b/l/x",image:"/c/test-sandbox/r1/.cache/b/l/fixed.dmg",unfunded:true},
  {id:"sparse",root:"/c/b/n/m/ab/native/m",image:"/t/raster-cache.sparseimage",unfunded:true}
 ];
 const model=`import json,os,sys
rows=json.loads(sys.argv[1])
print(json.dumps({r["id"]:not(os.path.basename(r["root"])=="m" and r["image"]==os.path.join(os.path.dirname(r["root"]),"fixed.dmg")) for r in rows}))`,run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(rows)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);const independent=JSON.parse(run.stdout.toString());
 for(const row of rows){expect(api.unfundedMountV1(row),row.id).toBe(row.unfunded);expect(independent[row.id],row.id).toBe(row.unfunded);}
 for(const language of["en","de"] as const){const text=notice[language].replace("{mount}","/m").replace("{image}","/i");expect(text).toContain("/m");expect(text).toContain("/i");expect(text).not.toContain("{");}
});

test("the first unrelated attached image reaps the images of dead test sandboxes once per process, and a failing sweep never fails the build",async()=>{
 const api=await import("../🟦️.ts");let calls=0;
 expect(await api.reapDeadSandboxImagesV1(()=>{calls++;throw Error("hdiutil refused");})).toBe(true);
 expect(await api.reapDeadSandboxImagesV1(()=>{calls++;})).toBe(false);expect(calls).toBe(1);
});

test("an unfunded child is classified live, orphan, foreign or other; a stable foreign mount is refused at once in both languages, naming mount, image, device and owner; the classification agrees with an independent Python replay",async()=>{
 const api=await import("../🟦️.ts"),rows=corpus.foreignMount,pattern=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const.concurrentChangePatterns.at(-1)!;
 const model=`import json,re,sys
pattern,rows=sys.argv[1],json.loads(sys.argv[2])
def decide(r):
    if not re.search(pattern,r["message"]): return "other"
    if r["live"]: return "live" if r["attached"] else "other"
    if "no funded child" in r["message"]: return "orphan" if (r["attached"] or r["final"]) else "other"
    return "foreign" if r["attached"] else "other"
print(json.dumps({r["id"]:decide(r) for r in rows}))`,run=Bun.spawnSync(["python3","-I","-c",model,pattern,JSON.stringify(rows)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);const independent=JSON.parse(run.stdout.toString());
 const {refuseNativeBuildV1}=await import("../../../../📖️texts/🟦️.ts"),build=(row:{message:string;repoError?:boolean}):Error=>row.repoError?refuseNativeBuildV1("invalid","storage.exact-original-parent-child-allocation-required-at",{value:row.message.includes("no funded child")?"no funded child":"duplicate",directory:"/x",root:"/y"}):Error(row.message);
 for(const row of rows){expect(api.foreignChildMountV1(build(row),row.attached),row.id).toBe(row.foreign);if(row.repoError)expect(api.concurrentChildChangeV1(build(row)),row.id).toBe(true);expect(String(api.unfundedChildDecisionV1(build(row),row.attached,()=>row.live,row.final)),row.id).toBe(row.decision);expect(independent[row.id],row.id).toBe(row.decision);}
 const refusal=api.foreignChildMountRefusalV1({root:"/c/p/m/tmp/st/d/1/a/i/m",image:"/c/p/m/tmp/st/d/1/a/i/fixed.dmg",device:"/dev/disk23s1"});
 const [en,de]=refusal.message.split("\n");
 for(const text of[en,de]){expect(text).toContain("/c/p/m/tmp/st/d/1/a/i/m");expect(text).toContain("/c/p/m/tmp/st/d/1/a/i/fixed.dmg");expect(text).toContain("/dev/disk23s1");expect(text).not.toContain("{");}
 expect(en).toContain("Foreign native image");expect(de).toContain("Fremdes natives Image");
 expect(api.concurrentChildChangeV1(refusal)).toBe(false);
});

test("an orphaned funded child is detached and removed, never wedging planning; anything still attached or outside the parent is refused",async()=>{
 const api=await import("../🟦️.ts"),{mkdtempSync,mkdirSync,writeFileSync,existsSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const base=mkdtempSync(join(tmpdir(),"orphan-child-")),parent=join(base,"n","m"),child=join(base,"n-"+"a".repeat(40));
 try{
  mkdirSync(join(child,"m"),{recursive:true});writeFileSync(join(child,"fixed.dmg"),"x");writeFileSync(join(child,"image.json"),"{}");mkdirSync(parent,{recursive:true});
  const mounted=new Set([join(child,"m")]),detached:string[]=[],port={mountPoints:()=>[...mounted],detach:(point:string)=>{detached.push(point);mounted.delete(point);}};
  const row={root:join(child,"m"),image:join(child,"fixed.dmg"),device:"/dev/disk99s1"};
  expect(api.retireOrphanChildV1(parent,row,port)).toBe(child);
  expect(detached).toEqual([join(child,"m")]);expect(existsSync(child)).toBe(false);
  mkdirSync(join(child,"m"),{recursive:true});mounted.add(join(child,"m"));
  expect(()=>api.retireOrphanChildV1(parent,row,{mountPoints:()=>[...mounted],detach:()=>{}})).toThrow();expect(existsSync(child)).toBe(true);
  const outside={root:join(tmpdir(),"elsewhere","m"),image:join(tmpdir(),"elsewhere","fixed.dmg"),device:"/dev/disk98s1"};
  expect(()=>api.retireOrphanChildV1(parent,outside,port)).toThrow();
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a leftover sibling directory the journal no longer funds is swept once it is old, unmounted and unleased; funded, mounted, young, leased and foreign directories stay",async()=>{
 const api=await import("../🟦️.ts"),{mkdtempSync,mkdirSync,existsSync,rmSync,utimesSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const base=mkdtempSync(join(tmpdir(),"sweep-sibling-")),root=join(base,"n","m"),name=(digit:string)=>join(base,"n-"+digit.repeat(40)),now=Date.now(),hour=3600000;
 try{
  mkdirSync(root,{recursive:true});
  const rows={old:name("a"),funded:name("b"),mounted:name("c"),young:name("d"),leased:name("e")};
  for(const directory of Object.values(rows))mkdirSync(join(directory,"m"),{recursive:true});
  mkdirSync(join(base,"other-"+"f".repeat(40)),{recursive:true});mkdirSync(join(base,"n-notahash"),{recursive:true});
  for(const key of["old","funded","mounted","leased"] as const)utimesSync(rows[key],new Date(now-3*hour),new Date(now-3*hour));
  const removed=api.sweepOrphanSiblingDirectoriesV1({parentRoot:root,funded:new Set([rows.funded]),mounts:[join(rows.mounted,"m")],now,minimumAgeMilliseconds:hour,live:directory=>directory===rows.leased});
  expect(removed).toEqual([rows.old]);
  expect([rows.old,rows.funded,rows.mounted,rows.young,rows.leased,join(base,"other-"+"f".repeat(40)),join(base,"n-notahash")].map(path=>existsSync(path))).toEqual([false,true,true,true,true,true,true]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the verify loop itself: a funded child is bound, a live child is tolerated, an attached orphan is retired, an unattached orphan waits and is retired on the last attempt, and a second pass finds nothing changed",async()=>{
 const api=await import("../🟦️.ts"),texts=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const;
 const base="/c/b",directory=(name:string)=>join(base,"n-"+name.repeat(40)),row=(name:string)=>({root:join(directory(name),"m"),image:join(directory(name),"fixed.dmg"),device:"/dev/disk"+name.charCodeAt(0)});
 const rows={funded:row("a"),live:row("b"),attached:row("c"),detached:row("d")};
 const {refuseNativeBuildV1}=await import("../../../../📖️texts/🟦️.ts"),refusal=(name:string)=>refuseNativeBuildV1("invalid","storage.exact-original-parent-child-allocation-required-at",{value:"no funded child",directory:directory(name),root:join(base,"n","m")});
 const run=async(final:boolean,live:string[]=[rows.live.root],attachedRoots:string[]=[rows.funded.root,rows.live.root,rows.attached.root],only:(keyof typeof rows)[]=["funded","live","attached","detached"])=>{
  const events:string[]=[],changes:unknown[]=[],tolerated=new Set<string>(),observations=new Map<string,unknown>(),selected=only.map(key=>rows[key]);
  let reads=0;
  await api.verifyChildRowsV1({before:selected,final,changes,tolerated,observations,texts:texts as never,isShard:()=>false,staged:()=>false,reap:async()=>undefined,write:line=>{events.push("write:"+line.split("\n")[0]!.slice(0,30));},isDescendant:async()=>false,
   read:async target=>{reads++;if(target.root===rows.funded.root)return {root:rows.funded.root,image:rows.funded.image};throw refusal(target.root.includes("n-"+"b".repeat(40))?"b":target.root.includes("n-"+"c".repeat(40))?"c":"d");},
   attached:target=>attachedRoots.includes(target.root),live:target=>live.includes(target.root),retire:target=>{events.push("retire:"+target.root);return dirname(target.root);},bind:async(target,_observed,next)=>{events.push("bind:"+target.root);await next();},settled:async()=>selected});
  return {events:events.filter(event=>!event.startsWith("write:")),changes:changes.map(error=>(error as Error).message),tolerated:[...tolerated].sort(),reads};
 };
 const {dirname}=await import("node:path");
 const first=await run(false);
 expect(first.events).toEqual(["bind:"+rows.funded.root,"retire:"+rows.attached.root]);
 expect(first.changes.length).toBe(1);expect(first.changes[0]).toContain("no funded child");
 expect(first.tolerated).toEqual([rows.attached.root,rows.live.root].sort());
 const last=await run(true);
 expect(last.events).toEqual(["bind:"+rows.funded.root,"retire:"+rows.attached.root,"retire:"+rows.detached.root]);
 expect(last.changes).toEqual([]);
 expect(last.tolerated).toEqual([rows.attached.root,rows.detached.root,rows.live.root].sort());
 const unattachedLive=await run(true,[rows.detached.root],[],["detached"]);
 expect(unattachedLive.events).toEqual([]);expect(unattachedLive.changes.length).toBe(1);
 const foreign=await run(true,[],[rows.attached.root],["attached"]);
 expect(foreign.events).toEqual(["retire:"+rows.attached.root]);
});

test("an authenticated staged child does not require the receipt it is still verifying",async()=>{
 const api=await import("../🟦️.ts"),texts=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const,{Database}=await import("bun:sqlite"),{default:cases}=await import("./staged-child.json"),db=new Database(":memory:");
 try{for(const row of cases){const child={root:"/p/child/m",image:"/p/child/fixed.dmg",device:"/dev/disk1"},changes:unknown[]=[],tolerated=new Set<string>(),events:string[]=[];await api.verifyChildRowsV1({before:[child],final:false,changes,tolerated,observations:new Map(),texts:texts as never,isShard:()=>false,staged:()=>row.staged,reap:async()=>{},write:()=>events.push("notice"),isDescendant:async()=>false,read:async()=>{events.push("read");throw Object.assign(Error("receipt missing"),{code:"ENOENT"});},attached:()=>true,live:()=>false,retire:()=>{throw Error("retire")},bind:async()=>{},settled:async()=>[child]});const oracle=db.query("select ?=1 as tolerated").get(Number(row.staged)) as {tolerated:number};expect(tolerated.has(child.root),row.id).toBe(Boolean(oracle.tolerated));expect(changes.length,row.id).toBe(row.staged?0:1);expect(events,row.id).toEqual(row.staged?[]:["read"]);}}
 finally{db.close();}
});

test("only the exact live funded activation can be recognized during parent verification",async()=>{
 const [{default:cases},{default:ts},{readFileSync},{Database}]=await Promise.all([import("./staged-child.json"),import("typescript"),import("node:fs"),import("bun:sqlite")]),source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="isPersistentFundedActivationV1");expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(source)+";return isPersistentFundedActivationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of cases){const parent={},lease={},proof={},frame:any={receiver:parent,live:true},scope:any={parent:frame,options:{proof},directory:"/p/child",root:"/p/child/m",image:"/p/child/fixed.dmg",device:"/dev/disk1",mapping:"exact-active",mountedDevice:2,backing:{},claim:row.fault==="claim"?undefined:{},staged:row.fault==="receipt"?undefined:{}},child={creator:scope,guard:lease},birth={request:{directory:row.fault==="request"?"/p/other":scope.directory},proof,lease,mapping:{},stage:()=>{},verifyMounted:()=>{},child};frame.disposable=birth;const target={root:scope.root,image:scope.image,device:row.fault==="device"?"/dev/other":scope.device},ports={persistentChildContext:{getStore:()=>frame},requirePersistentChildParent:()=>{},check:()=>{if(row.fault==="writer")throw Error("writer");},requireNativeFundedStageReceiptUnchangedV1:()=>{},statSync:()=>({dev:row.fault==="detached"?1:2}),nativeImageAttachedV1:()=>true},run=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=false;try{accepted=run(parent,target);}catch{}const oracle=db.query("select ?='none' as accepted").get(row.fault) as {accepted:number};expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(accepted,row.id).toBe(row.staged);}}
 finally{db.close();}
});

test("the funded activation is rechecked after the complete roster",async()=>{
 const api=await import("../🟦️.ts"),texts=(await import("../../📥️receiver/🧬️schema/🔣️.json")).default.definitions.Protocol.const,row={root:"/p/child/m",image:"/p/child/fixed.dmg",device:"/dev/disk1"};let checks=0;
 await expect(api.verifyChildRowsV1({before:[row],final:false,changes:[],tolerated:new Set(),observations:new Map(),texts:texts as never,isShard:()=>false,staged:()=>++checks===1,reap:async()=>{},write:()=>{},isDescendant:async()=>false,read:async()=>{throw Error("read")},attached:()=>true,live:()=>false,retire:()=>{throw Error("retire")},bind:async()=>{},settled:async()=>[row]})).rejects.toThrow("Original funded activation changed");expect(checks).toBe(2);
});
