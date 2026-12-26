import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdir,mkdtemp,readdir,readFile,rename,rm,truncate,utimes,writeFile} from "node:fs/promises";
import {existsSync,readdirSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import {fileURLToPath} from "node:url";
import cases from "./🔣️.json";
import holderCases from "./🔣️holders.json";
import {spawnSync} from "node:child_process";
import schema from "../🧬️schema/🔣️.json";
import {createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {checkResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {buildGraphWriterOptionalPathAdmittedV1,isBuildGraphOptionalCachePathV1,repositoryBuildGraphWriterDirectoryV1,withBuildGraphOptionalPublicationsV1,withRepositoryBuildGraphSelectionV1} from "../../../../📥️inputs/💾️storage/🟨️.mjs";
import {optionalAcceleratorV1,optionalEntryOfV1,retireBuildGraphOptionalGroupsLruV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts";
import {openOwnerCheckpointV1,openProgressOwnerCheckpointV1,progressBudgetBytesV1,progressHeadroomVerdictV1,scopeHeldV1,type CheckpointDeclineV1} from "../🟦️.ts";
const declined:CheckpointDeclineV1={reason:"disk-headroom",availableBytes:1,neededBytes:2,reserveBytes:3,capacityBytes:4};
import {observeOwnerFactsMemoizedV1} from "../../🟦️.ts";
import type * as observationV1 from "../../../../👁️observation/🟨️.mjs";
import {readAdmissionMemoV1} from "../../🧠️admission-memo/🟦️.ts";

const digest=(letter:string)=>letter.repeat(64);
const suffix=(index:number)=>{
 const {owner,targets,inputs}=cases.questions[index]!;
 return owner+"\0"+JSON.stringify([targets,inputs]);
};
const result=(index:number,revision:number)=>({
 facts:{project:{name:cases.questions[index]!.owner,targets:{}},files:["manifest-"+index],dependencies:[]},
 rows:[{kind:"exists"as const,path:"/root/manifest-"+index,fact:revision===1}],
});
const observed=(rows:readonly observationV1.SourceObservationV1[],retained:()=>void):Pick<typeof observationV1,"captureObservedSourceInputsV1"|"retainObservedRowsV1">=>({captureObservedSourceInputsV1:async<T>(observe:()=>T|PromiseLike<T>)=>({value:await observe(),observations:[...rows],authorityObservations:[]}),retainObservedRowsV1:retained});
const port=(signal?:AbortSignal)=>({
 check:()=>signal?.throwIfAborted(),
 yieldContinuation:async()=>signal?.throwIfAborted(),
 publish:(_paths:readonly string[],_plan:unknown,write:()=>void)=>{write();return true as const;},
});
const fixture=async(body:(directory:string)=>Promise<void>)=>{
 const directory=await mkdtemp(join(tmpdir(),"owner-checkpoint-"));
 try{await body(directory);}finally{await rm(directory,{recursive:true,force:true});}
};

test("an interrupted discovery lends only exact questions holding current observations",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 for(const [index,question] of cases.questions.entries())writer.save(suffix(index),result(index,question.revision));
 writer.flush();
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 const revisions=cases.questions.map(({revision})=>revision);
 for(const {question,revision} of cases.changes)revisions[question]=revision;
 const reused:number[]=[],discovered:number[]=[];
 for(const index of revisions.keys()){
  const capture=result(index,revisions[index]!);
  await observeOwnerFactsMemoizedV1({
   key:cases.scope+"\0"+cases.format+"\0"+suffix(index),
   recover:async()=>reopened.read(suffix(index)),
   persist:entry=>reopened.save(suffix(index),entry),
   hold:async rows=>JSON.stringify(rows)===JSON.stringify(capture.rows),
   observation:observed(capture.rows,()=>{reused.push(index);}),
   observe:async()=>{discovered.push(index);return capture.facts;},
  });
 }
 reopened.flush();
 expect({reused,discovered}).toEqual(cases.expected);
 const database=new Database(":memory:");
 try{
  const oracle=database.query(`SELECT old.key AS question FROM json_each(?) old JOIN json_each(?) actual ON old.key=actual.key WHERE json_extract(old.value,'$.revision')=actual.value ORDER BY old.key`).all(JSON.stringify(cases.questions),JSON.stringify(revisions));
  expect(reused).toEqual(oracle.map(row=>(row as {question:number}).question));
 }finally{database.close();}
 const repaired=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await repaired.read(suffix(1))).toEqual(result(1,2));
 expect(await repaired.read("owner-a\0"+JSON.stringify([["preview"],[]]))).toBeUndefined();
}));

test("foreign scopes, formats, corrupt values and interrupted temporary writes are misses",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),result(0,1));
 writer.save(suffix(1),result(1,1));writer.flush();
 const names=(await readdir(directory)).sort();
 expect(names.length).toBe(2);
 const path=join(directory,names[0]!);
 const bytes=await readFile(path);bytes[bytes.length-1]^=1;await writeFile(path,bytes);
 await writeFile(join(directory,"02.pack.tmp"),bytes);
 const read=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await read.read(suffix(0))).toBeUndefined();
 expect(await read.read(suffix(1))).toEqual(result(1,1));
 expect(await (await openOwnerCheckpointV1(directory,digest("c"),cases.format,port())).read(suffix(1))).toBeUndefined();
 expect(await (await openOwnerCheckpointV1(directory,cases.scope,digest("c"),port())).read(suffix(1))).toBeUndefined();
 expect(await readAdmissionMemoV1(path,cases.scope,()=>true)).toBeUndefined();
 const abort=new AbortController();abort.abort(Error("fixture cancelled"));
 await expect(openOwnerCheckpointV1(directory,cases.scope,cases.format,port(abort.signal))).rejects.toThrow("fixture cancelled");
}));

test("a killed worker leaves every completed owner durable",()=>fixture(async directory=>{
 const child=Bun.spawn([process.execPath,fileURLToPath(new URL("./👷️child/📜️script.ts",import.meta.url)),directory],{
  stdout:"pipe",stderr:"inherit",
 });
 try{
  const stream=child.stdout.getReader();
  try{expect(new TextDecoder().decode((await stream.read()).value)).toBe("ready\n");}finally{stream.releaseLock();}
 }finally{
  child.kill();
  await child.exited;
 }
 const resumed=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await resumed.read(suffix(0))).toEqual(result(0,1));
 expect(await resumed.read(suffix(1))).toEqual(result(1,1));
}));

test("a read in another scope with equal inputs restores every owner of the earlier read, and changed inputs are not restored as equal",()=>fixture(async directory=>{
 const inference=join(directory,"inference"),scopeA=cases.scope,scopeB=digest("d");
 const first=await openProgressOwnerCheckpointV1(inference,scopeA,cases.format,port());
 for(let index=0;index<cases.questions.length;index++)first.save(suffix(index),result(index,1));
 expect(first.flush()).toBe(true);
 expect(first.stats()).toMatchObject({lost:0,declined:0,failed:0});
 const second=await openProgressOwnerCheckpointV1(inference,scopeB,cases.format,port());
 for(let index=0;index<cases.questions.length;index++)expect(await second.read(suffix(index)),"owner "+index).toEqual(result(index,1));
 expect(await second.read("unknown\0[[],[]]")).toBeUndefined();
 const otherFormat=await openProgressOwnerCheckpointV1(inference,scopeB,digest("e"),port());
 expect(await otherFormat.read(suffix(0))).toBeUndefined();
 second.save(suffix(0),result(0,2));second.flush();
 const third=await openProgressOwnerCheckpointV1(inference,digest("f"),cases.format,port());
 expect(await third.read(suffix(0))).toEqual(result(0,2));
}));

test("more than three earlier scopes are all read, and scopes beyond the byte budget or age are removed",()=>fixture(async directory=>{
 const inference=join(directory,"inference"),scopes=["1","2","3","4","5"].map(digest);
 for(const [at,scope] of scopes.entries()){const writer=await openProgressOwnerCheckpointV1(inference,scope,cases.format,port());writer.save(suffix(at%cases.questions.length),result(at%cases.questions.length,1));writer.flush();}
 const reader=await openProgressOwnerCheckpointV1(inference,digest("9"),cases.format,port());
 for(let at=0;at<scopes.length;at++)expect(await reader.read(suffix(at%cases.questions.length)),"scope "+at).toBeDefined();
 const pruned=await openProgressOwnerCheckpointV1(inference,digest("9"),cases.format,port(),undefined,{budgetBytes:1});
 expect((await readdir(join(inference,"progress"))).length,"scopes still being written are never removed for budget").toBeGreaterThanOrEqual(5);
 const quiet=await openProgressOwnerCheckpointV1(inference,digest("9"),cases.format,port(),undefined,{budgetBytes:1,quietMilliseconds:0,alive:()=>false});
 expect((await readdir(join(inference,"progress"))).length).toBeLessThanOrEqual(2);
 expect(quiet.stats().failed).toBe(0);
 const aged=await openProgressOwnerCheckpointV1(inference,digest("8"),cases.format,port(),undefined,{now:Date.now()+30*86_400_000,alive:()=>false});
 expect(await readdir(join(inference,"progress"))).toEqual([digest("8")]);
 expect(aged.stats().declined).toBe(0);
 expect(pruned.stats().failed).toBe(0);
}));

test("a declined or failed publish is counted and never silent, and the owner stays pending until a later flush persists it",()=>fixture(async directory=>{
 const inference=join(directory,"inference");let refuse=true;
 const checkpoint=await openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,{...port(),publish:(_paths:readonly string[],_plan:unknown,write:()=>void)=>{if(refuse)return declined;write();return true as const;}});
 checkpoint.save(suffix(0),result(0,1));
 expect(checkpoint.flush()).toBe(false);
 expect(checkpoint.stats()).toMatchObject({declined:2,pending:1,written:0,lastDecline:declined});
 refuse=false;
 expect(checkpoint.flush()).toBe(true);
 expect(checkpoint.stats()).toMatchObject({pending:0,written:1});
}));

test("a full journal rolls its oldest slot keeping its live owners and oversized leaves are ordinary misses",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),result(0,1));
 writer.save(suffix(1),result(1,1));writer.flush();
 const [first,second]=(await readdir(directory)).sort();
 const bytes=await readFile(join(directory,second!)),newline=bytes.indexOf(10);
 const header=JSON.parse(bytes.subarray(0,newline).toString("utf8"));
 header.sequence=schema.$defs.Limits.const.slots-1;
 await rename(join(directory,second!),join(directory,"ff.pack"));
 await writeFile(join(directory,"ff.pack"),Buffer.concat([Buffer.from(JSON.stringify(header)+"\n"),bytes.subarray(newline+1)]));
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 reopened.save(suffix(2),result(2,1));
 expect(await reopened.read(suffix(0))).toEqual(result(0,1));
 expect(await reopened.read(suffix(1))).toEqual(result(1,1));
 expect(await reopened.read(suffix(2))).toEqual(result(2,1));
 expect((await readdir(directory)).sort()).toEqual([first!,"ff.pack"]);

 await truncate(join(directory,"ff.pack"),schema.$defs.Limits.const.maximumPackBytes+1);
 expect(await (await openOwnerCheckpointV1(directory,cases.scope,cases.format,port())).read(suffix(1))).toBeUndefined();
}));

test("a stale complete memo can borrow a newer durable owner repair",()=>fixture(async directory=>{
 const scope=digest("e"),key=scope+"\0"+cases.format+"\0"+suffix(0),stale=result(0,1),fresh=result(0,2);
 const observation=observed(stale.rows,()=>{});
 await observeOwnerFactsMemoizedV1({key,observation,hold:async()=>true,observe:async()=>stale.facts});
 (await openOwnerCheckpointV1(directory,scope,cases.format,port())).save(suffix(0),fresh);
 const checkpoint=await openOwnerCheckpointV1(directory,scope,cases.format,port());
 expect(await observeOwnerFactsMemoizedV1({
  key,observation,recover:()=>checkpoint.read(suffix(0)),
  hold:async rows=>JSON.stringify(rows)===JSON.stringify(fresh.rows),
  observe:async()=>{throw Error("Durable repair should satisfy the stale memo question");},
 })).toEqual(fresh.facts);
}));

test("large owner facts and quota refusal do not publish bytes",()=>fixture(async directory=>{
 let requested=0;
 const checkpoint=await openOwnerCheckpointV1(directory,cases.scope,cases.format,{
  ...port(),
  publish:()=>{requested++;return declined;},
 });
 const normal=result(0,1);
 checkpoint.save(suffix(0),{...normal,facts:{...normal.facts,files:["x".repeat(schema.$defs.Limits.const.maximumPackBytes+1)]}});
 expect(requested).toBe(0);
 checkpoint.save(suffix(0),normal);
 expect(requested).toBe(1);
 expect(await readdir(directory)).toEqual([]);
}));

test("every completed owner is durable at once, so retries of a killed read accumulate monotonically",()=>fixture(async directory=>{
 const {owners,completedPerAttempt,refusedFirstPublish}=cases.accumulation,suffixOf=(at:number)=>"owner-"+at+"\0[[],[]]",entry=(at:number)=>({facts:{project:{name:"owner-"+at,targets:{}},files:[],dependencies:[]},rows:[{kind:"exists"as const,path:"/root/"+at,fact:true}]});
 let refused=refusedFirstPublish,done=0;
 const restore=async(writer:Awaited<ReturnType<typeof openOwnerCheckpointV1>>)=>{let count=0;for(let at=0;at<owners;at++)if(await writer.read(suffixOf(at)))count++;return count;};
 for(const completed of completedPerAttempt){
  const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,{...port(),publish:(_paths,_plan,write)=>{if(refused){refused=false;return declined;}write();return true as const;}});
  expect(await restore(writer)).toBe(done);
  for(let at=done;at<done+completed;at++)writer.save(suffixOf(at),entry(at));
  done+=completed;
 }
 expect(await restore(await openOwnerCheckpointV1(directory,cases.scope,cases.format,port()))).toBe(owners);
}));

test("a pack whose owners were all saved again is retired by the publication of the newer pack, so rediscovered owners never fill the quota",()=>fixture(async directory=>{
 const plans:{paths:readonly string[];delta:number}[]=[],writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,{...port(),publish:(paths,plan:{retainedDeltaBytes:number},write)=>{plans.push({paths,delta:plan.retainedDeltaBytes});write();return true as const;}});
 writer.save(suffix(0),result(0,1));writer.save(suffix(1),result(1,1));
 expect((await readdir(directory)).sort()).toEqual(["00.pack","01.pack"]);
 writer.save(suffix(0),result(0,2));
 expect((await readdir(directory)).sort()).toEqual(["01.pack","02.pack"]);
 expect(plans.at(-1)!.paths.map(path=>path.slice(path.lastIndexOf(sep)+1))).toEqual(["02.pack","02.pack.tmp","00.pack"]);
 expect(plans.at(-1)!.delta).toBeLessThan(plans[0]!.delta);
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await reopened.read(suffix(0))).toEqual(result(0,2));expect(await reopened.read(suffix(1))).toEqual(result(1,1));
}));

test("a refused publish keeps the owner pending and the next completion persists both",()=>fixture(async directory=>{
 let refuse=true;
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,{...port(),publish:(_paths,_plan,write)=>{if(refuse)return declined;write();return true as const;}});
 writer.save(suffix(0),result(0,1));
 expect(await readdir(directory)).toEqual([]);
 refuse=false;
 writer.save(suffix(1),result(1,1));
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await reopened.read(suffix(0))).toEqual(result(0,1));
 expect(await reopened.read(suffix(1))).toEqual(result(1,1));
}));

test("the flush of an aborted read writes the unflushed owners without live control, and a restart serves them",()=>fixture(async directory=>{
 const controller=new AbortController(),writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port(controller.signal));
 writer.save(suffix(0),result(0,1));
 controller.abort(new Error("interrupted"));
 expect(()=>writer.flush()).toThrow();
 expect(()=>writer.flush(true)).not.toThrow();
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect((await reopened.read(suffix(0)))?.facts).toEqual(result(0,1).facts);
}));

test("a giant owner of tens of thousands of rows is checkpointed and served again, so a restart does not rediscover it in memory-heavy children",()=>fixture(async directory=>{
 const rows=Array.from({length:60000},(_,at)=>({kind:"exists"as const,path:"/root/"+"deep/".repeat(12)+"file-"+at+".ts",fact:at%2===0})),entry={facts:result(0,1).facts,rows};
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),entry);writer.flush();
 const files=await readdir(directory);
 expect(files.length).toBe(1);
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port()),served=await reopened.read(suffix(0));
 expect(served?.rows.length).toBe(60000);expect(served?.rows[59999]).toEqual(rows[59999]);
 const pack=await readFile(join(directory,files[0]!)),header=JSON.parse(pack.subarray(0,pack.indexOf(10)).toString());
 expect(header.records[0].plainBytes).toBeGreaterThan(2*1048576);
 expect(pack.length).toBeLessThan(header.records[0].plainBytes);
}));

test("owner facts whose targets repeat nearly one input list are checkpointed in the size of one list and served equal",()=>fixture(async directory=>{
 const base=Array.from({length:3000},(_,at)=>"{workspaceRoot}/🧰️framework/file-"+at+".ts"),first=result(0,1);
 const targets=Object.fromEntries(Array.from({length:80},(_,at)=>["build-"+at,{inputs:[...base.slice(0,40+at),"{workspaceRoot}/extra-"+at+".md",...base.slice(40+at)]}]));
 const entry={facts:{...first.facts,project:{...first.facts.project,targets}},rows:first.rows};
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),entry);writer.flush();
 const files=await readdir(directory);
 expect(files.length).toBe(1);
 expect((await readFile(join(directory,files[0]!))).length).toBeLessThan(JSON.stringify(entry.facts).length/10);
 const served=await (await openOwnerCheckpointV1(directory,cases.scope,cases.format,port())).read(suffix(0));
 expect(served?.facts).toEqual(entry.facts);
}));

test("flush answers whether every finished owner is durable: an owner too large for the pack is lost for good",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),result(0,1));
 expect(writer.flush()).toBe(true);
 const large=result(1,1);
 large.facts.files=["x".repeat(schema.$defs.Limits.const.maximumPackBytes)];
 writer.save(suffix(1),large);
 expect(writer.flush()).toBe(false);
 writer.save(suffix(2),result(2,1));
 expect(writer.flush()).toBe(false);
}));

test("a restart never starts from zero: every one of 80 finished owners (more than one pack holds) is restored by the next worker",()=>fixture(async directory=>{
 const key=(index:number)=>"owner"+index+"\0"+JSON.stringify([[],[]]);
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 for(let index=0;index<80;index++)writer.save(key(index),{facts:{project:{name:"owner"+index,targets:{}},files:[],dependencies:[]},rows:[{kind:"exists" as const,path:"/root/"+index,fact:true}]});
 const resumed=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 let restored=0;
 for(let index=0;index<80;index++)if(await resumed.read(key(index))!==undefined)restored++;
 expect(restored).toBe(80);
 expect(writer.flush()).toBe(true);
}));

test("a pack needs the pack and a reserve of two GiB, or a tenth of a volume smaller than twenty: a 4 GiB image that is half full takes the packs of a graph read, a full one declines with the numbers",()=>{
 const GiB=1024**3,MiB=1024**2;
 expect(progressHeadroomVerdictV1({availableBytes:2*GiB,capacityBytes:4*GiB,neededBytes:40*MiB}),"run 15: 2.0 of 4.0 GiB free").toBe(true);
 expect(progressHeadroomVerdictV1({availableBytes:26*GiB,capacityBytes:228*GiB,neededBytes:40*MiB})).toBe(true);
 expect(progressHeadroomVerdictV1({availableBytes:2*GiB+39*MiB,capacityBytes:228*GiB,neededBytes:40*MiB}),"a big volume keeps its two GiB").toEqual({reason:"disk-headroom",availableBytes:2*GiB+39*MiB,neededBytes:40*MiB,reserveBytes:2*GiB,capacityBytes:228*GiB});
 expect(progressHeadroomVerdictV1({availableBytes:300*MiB,capacityBytes:4*GiB,neededBytes:40*MiB})).toMatchObject({reason:"disk-headroom",reserveBytes:Math.floor(4*GiB/10)});
 expect(progressHeadroomVerdictV1({availableBytes:Math.floor(4*GiB/10)+40*MiB,capacityBytes:4*GiB,neededBytes:40*MiB}),"exactly the reserve is enough").toBe(true);
});

test("the packs of other scopes may keep a share of the volume: a tenth of 4 GiB, between 64 MiB and 4 GiB",()=>{
 const GiB=1024**3,MiB=1024**2;
 expect(progressBudgetBytesV1(4*GiB)).toBe(Math.floor(4*GiB/10));expect(progressBudgetBytesV1(228*GiB)).toBe(4*GiB);expect(progressBudgetBytesV1(100*MiB)).toBe(64*MiB);expect(progressBudgetBytesV1(Infinity)).toBe(4*GiB);
});

const usedOf=(base:string)=>{let total=0;for(const scope of readdirSync(base))for(const file of readdirSync(join(base,scope))){const status=statSync(join(base,scope,file));if(status.isFile())total+=status.size;}return total;};

test("a near-full volume still gets its checkpoints: the packs of quiet other scopes are swept oldest first (cleaning), and the flush is declined with the numbers only when cleaning cannot make room (the guard)",()=>fixture(async directory=>{
 const MiB=1024**2,capacityBytes=100*MiB,inference=join(directory,"inference"),base=join(inference,"progress"),hex=(n:number)=>String(n).padStart(64,"0");
 const old=Date.now()/1000-3600,fresh=Date.now()/1000-5;
 const fill=async(rows:readonly(readonly[number,number,number])[])=>{for(const[n,age,size] of rows){await mkdir(join(base,hex(n)),{recursive:true});await writeFile(join(base,hex(n),"0.pack"),Buffer.alloc(size*MiB));await utimes(join(base,hex(n),"0.pack"),age,age);await utimes(join(base,hex(n)),age,age);}};
 const open=()=>openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,{...port(),publish:(_paths:readonly string[],plan:{peakBytes:number},write:()=>void)=>{const verdict=progressHeadroomVerdictV1({availableBytes:capacityBytes-usedOf(base),capacityBytes,neededBytes:plan.peakBytes});if(verdict!==true)return verdict;write();return true as const;}},undefined,{capacityBytes,budgetBytes:10**12});
 await mkdir(base,{recursive:true});await fill([[1,old-300,30],[2,old-200,30],[3,old-100,20],[4,fresh,15]]);
 expect(capacityBytes-usedOf(base),"the volume has 5 MiB free, under its reserve of 10 MiB").toBe(5*MiB);
 const checkpoint=await open();checkpoint.save(suffix(0),result(0,1));
 expect(checkpoint.stats()).toMatchObject({written:1,declined:0,sweeps:1});
 expect(checkpoint.stats().reclaimedBytes,"the oldest quiet scope went first and was enough").toBe(30*MiB);
 expect(existsSync(join(base,hex(1)))).toBe(false);expect(existsSync(join(base,hex(2)))).toBe(true);expect(existsSync(join(base,hex(4))),"a scope written to a moment ago is never touched").toBe(true);
 await rm(base,{recursive:true,force:true});await mkdir(base,{recursive:true});await fill([[5,fresh,95]]);
 const full=await open();full.save(suffix(1),result(1,1));
 expect(full.stats()).toMatchObject({written:0,declined:1,sweeps:0,lastDecline:{reason:"disk-headroom",reserveBytes:10*MiB,capacityBytes}});
 expect(existsSync(join(base,hex(5))),"nothing quiet to clean: the busy scope stays").toBe(true);
}));

const holderOf=(base:string,scope:string,pid:number)=>writeFile(join(base,scope,"holder.json"),JSON.stringify({version:1,holders:[{pid,startMs:1}]}));

test("a quiet scope with a live holder survives eviction by budget or age, a quiet scope whose holder is dead is evicted, and a granted scope needs no holder file",()=>fixture(async directory=>{
 const inference=join(directory,"inference"),base=join(inference,"progress"),hex=(n:number)=>String(n).padStart(64,"0"),old=Date.now()/1000-7200;
 for(const n of [1,2,3,4]){await mkdir(join(base,hex(n)),{recursive:true});await writeFile(join(base,hex(n),"0.pack"),Buffer.alloc(1024));await utimes(join(base,hex(n),"0.pack"),old,old);await utimes(join(base,hex(n)),old,old);}
 await holderOf(base,hex(1),111);await utimes(join(base,hex(1)),old,old);await holderOf(base,hex(2),222);await utimes(join(base,hex(2)),old,old);
 const alive=(holder:{pid:number})=>holder.pid===111;
 await openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,port(),undefined,{budgetBytes:1,quietMilliseconds:0,alive,granted:scope=>scope===hex(3),now:Date.now()+30*86_400_000});
 expect(existsSync(join(base,hex(1))),"held by a live pid: kept even beyond budget and age").toBe(true);
 expect(existsSync(join(base,hex(2))),"holder dead past quiet: evicted").toBe(false);
 expect(existsSync(join(base,hex(3))),"scope of a live grant: kept").toBe(true);
 expect(existsSync(join(base,hex(4))),"no holder, not granted: evicted").toBe(false);
 expect(scopeHeldV1(join(base,hex(1)),alive)).toBe(true);expect(scopeHeldV1(join(base,hex(2)),alive)).toBe(false);expect(scopeHeldV1(join(base,hex(4)),alive)).toBe(false);
}));

test("the scope of a process is held by the process and its parent, so a restarted worker under a living parent keeps it",()=>fixture(async directory=>{
 const inference=join(directory,"inference"),base=join(inference,"progress");
 await openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,port(),undefined,{holders:()=>[{pid:900001,startMs:5},{pid:900002,startMs:6}]});
 expect(scopeHeldV1(join(base,cases.scope),holder=>holder.pid===900002)).toBe(true);
 expect(scopeHeldV1(join(base,cases.scope),()=>false)).toBe(false);
 expect(scopeHeldV1(join(base,cases.scope)),"fake pids are gone").toBe(false);
 await openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,port());
 expect(scopeHeldV1(join(base,cases.scope)),"this very process holds its own scope").toBe(true);
}));

test("a directory deleted under the writer is made again and the owners still pending are written, and a directory replaced by a file is a typed failure that counts in a row",()=>fixture(async directory=>{
 const inference=join(directory,"inference"),base=join(inference,"progress"),own=join(base,cases.scope);
 const writer=await openProgressOwnerCheckpointV1(inference,cases.scope,cases.format,port(),undefined,{holders:()=>[{pid:900001,startMs:5}]});
 writer.save(suffix(0),result(0,1));
 expect(writer.stats()).toMatchObject({written:1,failed:0,recreated:0});
 await rm(base,{recursive:true,force:true});
 writer.save(suffix(1),result(1,1));
 expect(writer.stats()).toMatchObject({written:2,failed:0,recreated:1,pending:0});
 expect(writer.stats().failure).toBeUndefined();
 expect(scopeHeldV1(own,holder=>holder.pid===900001),"the lease is written again").toBe(true);
 const reader=await openProgressOwnerCheckpointV1(inference,digest("9"),cases.format,port());
 expect(await reader.read(suffix(1))).toEqual(result(1,1));
 await rm(own,{recursive:true,force:true});await writeFile(own,"not a directory");
 writer.save(suffix(2),result(2,1));writer.flush();
 expect(writer.stats()).toMatchObject({failed:2,pending:1,failure:{reason:"directory-changed",consecutive:2}});
}));

test("the holder rule equals the independent Python oracle on every vector",async()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️holders.py"),join(import.meta.dir,"🔣️holders.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as boolean[];
 await fixture(async directory=>{
  for(const [index,row] of holderCases.cases.entries()){
   const scope=join(directory,String(index));await mkdir(scope);await writeFile(join(scope,"holder.json"),row.record);
   expect(scopeHeldV1(scope,holder=>row.alive.includes(holder.pid)),row.name).toBe(row.held);
   expect(oracle[index],row.name).toBe(row.held);
  }
 });
});
