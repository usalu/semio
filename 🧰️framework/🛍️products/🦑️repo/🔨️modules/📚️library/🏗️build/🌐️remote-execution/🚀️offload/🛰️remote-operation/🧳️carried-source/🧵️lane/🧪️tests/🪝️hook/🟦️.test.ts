/** 🪝️ Contract: the worker of a carried source removes every lane its job built in after success, failure, cancel and time limit, only after the job's processes ended, says in the job's output what it did and never changes the job's result; no lane of anyone else is touched, one the job built and somebody else took since included. */
import{existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{afterAll,expect,test}from"bun:test";
import type{RemoteExecutionContentV1}from"../../../../../../🗄️content/🟦️.ts";
import{createRemoteOperationsV1}from"../../../../👷️worker/🟦️.ts";
import{sendCarriedSourceV1}from"../../../📤️send/🟦️.ts";
import{enterLaneV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{tryClaimV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import{watchCarriedLaneV1}from"../../🟦️.ts";
import{trimWorkerLanesV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧹️idle-trim/🟦️.ts";
import trim from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧹️idle-trim/🧬️schema/🔣️.json"with{type:"json"};
import{leftLaneV1}from"../🧱️left-lane/🟦️.ts";

/** 🗂️ A lease registry of this file's own: a lease held for a while is written down there, never in the one of the user. */
const registry=mkdtempSync(join(tmpdir(),"semio-hook-registry-"));process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=registry;afterAll(()=>rmSync(registry,{recursive:true,force:true}));
const signal=new AbortController().signal,cut={"g1-m01":{segment:2,bytes:50}},announcement=(lane:string)=>`[repo cargo] building in lane ${lane} (new), 1 of 32 lanes held / [repo cargo] Build in Spur ${lane} (new), 1 von 32 Spuren belegt\n`;
async function job(run:(at:{run:Extract<Awaited<ReturnType<ReturnType<typeof createRemoteOperationsV1>["begin"]>>,{kind:"run"}>;lane:(id:string)=>ReturnType<typeof leftLaneV1>;atStop:boolean[];log:(sha256:string)=>string;own:(id?:string)=>ReturnType<typeof leftLaneV1>;notes:string[];hold:()=>()=>void;fences:()=>string[]})=>Promise<void>,action="check",before:readonly string[]=[]){
 let held:Promise<void>|undefined;
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-carried-hook-"))),store=join(root,"store"),source=join(root,"source"),blobs=new Map<string,Uint8Array>(),atStop:boolean[]=[],notes:string[]=[];
 const lane=(id:string)=>{const left=leftLaneV1(store,id);left.release();return left;};
 const content={missing:async(_i:string,digests:readonly{hash:string}[])=>digests.filter(row=>!blobs.has(row.hash)),write:async(_i:string,digest:{hash:string},bytes:Uint8Array|AsyncIterable<Uint8Array>)=>{await held;blobs.set(digest.hash,bytes instanceof Uint8Array?Uint8Array.from(bytes):Buffer.concat(await Array.fromAsync(bytes)));},read:async(_i:string,digest:{hash:string})=>blobs.get(digest.hash)}as unknown as RemoteExecutionContentV1;
 let made:ReturnType<typeof leftLaneV1>|undefined;
 try{
  mkdirSync(source);mkdirSync(join(root,"checkout"));writeFileSync(join(source,"Cargo.toml"),"[workspace]\n");
  const request=await sendCarriedSourceV1({source,ledger:join(root,"ledger"),content,instance:"i",signal});
  const operations=createRemoteOperationsV1({root:join(root,"checkout"),replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined}as never,repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["cargo"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},directory:join(root,"operations"),artifacts:async()=>({content,instance:"i"}),carried:{lane:join(root,"lane"),checkout:join(root,"checkout"),units:join(store,"u")},note:(line:string)=>{notes.push(line);},fence:{platform:"darwin",prove:async()=>({kind:"confines"as const}),temporaryParent:root},watch:(()=>({beat(){},stage(){},end(){}}))as never,stop:async()=>{atStop.push(made!.exists());}}as never);
  for(const id of before)lane(id);
  const begun=await operations.begin({version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"cargo carried",arguments:{action,configuration:"prototype",packages:"a",workspace:["."]}},target:{kind:"worker",name:"g1-m04"},cut:{},language:"en",budget:{seconds:600,memoryMegabytes:2048},carriedSource:request}as never,signal);
  if(begun.kind!=="run")throw Error(JSON.stringify(begun));
  await run({run:begun,lane,atStop,notes,log:sha256=>new TextDecoder().decode(blobs.get(sha256)),own:(id="pown")=>made=lane(id),fences:()=>readdirSync(root).filter(name=>name.startsWith("semio-fence-")),hold:()=>{let release=()=>{};held=new Promise<void>(done=>{release=done;});return release;}});
 }finally{rmSync(root,{recursive:true,force:true});}
}
const answerOf=(streams:{stdout:Uint8Array})=>JSON.parse(new TextDecoder().decode(streams.stdout));
const streams=(exitCode:number)=>({exitCode,stdout:Buffer.from("out\n"),stderr:Buffer.from(exitCode===0?"Finished\n":"error: x\n")});

for(const exitCode of[0,101])test(`the lane goes after a job that ended with ${exitCode}, and the job's output says so`,()=>job(async({run,own,log})=>{
 const lane=own();run.onOutput?.(Buffer.from(announcement("pown")));
 const answer=answerOf(await run.finish(streams(exitCode)));run.dispose();await run.onEnd?.("ended");
 expect(lane.exists()).toBe(false);expect(readFileSync(lane.receipt,"utf8")).toBe("pown");
 expect(answer).toMatchObject({status:exitCode===0?"done":"failed",exitCode});
 expect(answer.tail.stderr).toContain("removed lane pown");expect(log(answer.artifacts[0].sha256)).toContain("Spur pown entfernt");
}),60000);

for(const how of["cancelled","timeout"]as const)test(`the lane goes after ${how}, only once the processes were stopped`,()=>job(async({run,own,atStop})=>{
 const lane=own();run.onSpawn?.(4242);run.onOutput?.(Buffer.from(announcement("pown")));
 run.dispose();expect(lane.exists()).toBe(true);
 await run.onEnd?.(how);
 expect(atStop).toEqual([true]);expect(lane.exists()).toBe(false);expect(readFileSync(lane.receipt,"utf8")).toBe("pown");
}),60000);

for(const exitCode of[0,101])test(`a refused lane stays, is named in the output and leaves the exit code ${exitCode}`,()=>job(async({run,own})=>{
 const lane=own(),claim=tryClaimV1(join(lane.units,"k"),"lane-pown")!;
 try{
  run.onOutput?.(Buffer.from(announcement("pown")));
  const result=await run.finish(streams(exitCode)),answer=answerOf(result);run.dispose();await run.onEnd?.("ended");
  expect(lane.exists()).toBe(true);expect(result.exitCode).toBe(exitCode===0?0:1);expect(answer).toMatchObject({status:exitCode===0?"done":"failed",exitCode});
  for(const text of["lane pown stays","Spur pown bleibt"]){expect(answer.tail.stderr).toContain(text);expect(exitCode===0?answer.tail.stdout:JSON.stringify(answer.fault)).toContain(text);}
 }finally{claim.release();}
}),60000);

test("a job that builds twice in new lanes leaves neither of them",()=>job(async({run,lane,own})=>{
 const mine=own(),second=lane("psecond");
 run.onOutput?.(Buffer.from(announcement("pown")));run.onOutput?.(Buffer.from(announcement("psecond")));
 const answer=answerOf(await run.finish(streams(0)));run.dispose();await run.onEnd?.("ended");
 expect([mine.exists(),second.exists()]).toEqual([false,false]);expect([mine,second].map(row=>readFileSync(row.receipt,"utf8"))).toEqual(["pown","psecond"]);
 for(const id of["pown","psecond"])expect(answer.tail.stderr).toContain("removed lane "+id);
}),60000);

test("of two new lanes the one that cannot go yet stays marked, and the next maintenance takes it",()=>job(async({run,lane})=>{
 const mine=lane("p0a1b2"),second=lane("p3c4d5"),claim=tryClaimV1(join(mine.units,"k"),"lane-p0a1b2")!,trim=()=>trimWorkerLanesV1("/unused",undefined,{units:mine.units,quotaBytes:1e12,say:()=>{}});
 run.onOutput?.(Buffer.from(announcement("p0a1b2")+announcement("p3c4d5")));
 try{const answer=answerOf(await run.finish(streams(0)));run.dispose();await run.onEnd?.("ended");expect([mine.exists(),second.exists()]).toEqual([true,false]);expect(answer.tail.stdout).toContain("lane p0a1b2 stays");}finally{claim.release();}
 expect((await trim()).removed.map(row=>[row.id,row.reason])).toEqual([["p0a1b2","carried"]]);expect(mine.exists()).toBe(false);
}),60000);

for(const exitCode of[0,101])test(`the lane is gone before the log is handed in, so a hand-in that hangs or is cancelled leaves none, exit code ${exitCode}`,()=>job(async({run,own,hold})=>{
 const lane=own();run.onOutput?.(Buffer.from(announcement("pown")));
 const release=hold(),ending=run.finish(streams(exitCode));
 for(let tries=0;tries<500&&lane.exists();tries++)await Bun.sleep(10);
 expect(lane.exists()).toBe(false);release();await ending;run.dispose();await run.onEnd?.("cancelled");
}),60000);

test("a job ended by its limit whose lane cannot go yet leaves it marked, and the next maintenance takes it once it is idle",()=>job(async({run,lane})=>{
 const mine=lane("p0a1b2"),claim=tryClaimV1(join(mine.units,"k"),"lane-p0a1b2")!,trim=()=>trimWorkerLanesV1("/unused",undefined,{units:mine.units,quotaBytes:1e12,say:()=>{}});
 run.onSpawn?.(4242);run.onOutput?.(Buffer.from(announcement("p0a1b2")));
 try{expect((await trim()).removed).toEqual([]);run.dispose();await run.onEnd?.("timeout");expect(mine.exists()).toBe(true);expect((await trim()).removed).toEqual([]);}finally{claim.release();}
 expect((await trim()).removed.map(row=>row.reason)).toEqual(["carried"]);expect(mine.exists()).toBe(false);expect(readFileSync(mine.receipt,"utf8")).toBe("p0a1b2");
}),60000);

for(const exitCode of[0,101])test(`a fenced carried test gives back its temporary folder before its lane goes, and its answer keeps the fence, exit code ${exitCode}`,()=>job(async({run,own,hold,fences})=>{
 const lane=own();run.onOutput?.(Buffer.from(announcement("pown")));
 expect(fences()).toHaveLength(1);
 const release=hold(),ending=run.finish(streams(exitCode));
 for(let tries=0;tries<500&&lane.exists();tries++)await Bun.sleep(10);
 expect([fences(),lane.exists()]).toEqual([[],false]);release();
 const result=await ending,answer=answerOf(result);run.dispose();await run.onEnd?.("ended");
 expect((result as{auxiliary?:readonly unknown[]}).auxiliary).toHaveLength(1);
 for(const text of["only inside the fence","removed lane pown"])expect(answer.tail.stderr).toContain(text);
},"test"),60000);

type Job=Parameters<Parameters<typeof job>[0]>[0];
const ends=[0,101,"cancelled","timeout"]as const,mineId="p0a1b2";
const contents=(lane:ReturnType<typeof leftLaneV1>)=>readdirSync(lane.base,{recursive:true,withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>{const path=join(entry.parentPath,entry.name);return[path.slice(lane.base.length),readFileSync(path,"utf8")];}).sort();
const snapshot=(lane:ReturnType<typeof leftLaneV1>)=>{const held=contents(lane);return()=>{expect(lane.exists()).toBe(true);expect(contents(lane)).toEqual(held);expect(existsSync(lane.receipt)).toBe(false);};};
const stood=(lanes:string)=>[`other lanes of before the job that still stand: ${lanes}`,`weitere Spuren von vor dem Auftrag, die noch stehen: ${lanes}`];
async function ended({run,atStop,notes}:Job,mine:ReturnType<typeof leftLaneV1>,end:(typeof ends)[number]){
 if(typeof end==="number"){
  const answer=answerOf(await run.finish(streams(end)));run.dispose();await run.onEnd?.("ended");
  expect(answer).toMatchObject({status:end===0?"done":"failed",exitCode:end});expect(answer.tail.stderr).toContain(notes.filter(line=>line.startsWith("[carried lane]")).join("\n"));
 }else{run.dispose();await run.onEnd?.(end);expect(atStop).toEqual([true]);}
 expect(mine.exists()).toBe(false);expect(readFileSync(mine.receipt,"utf8")).toBe(mine.id);
 const said=notes.filter(line=>line.startsWith("[carried lane]")).join("\n");
 expect(said).toMatch(new RegExp(`removed lane ${mine.id}(?![a-z0-9])`,"u"));
 return said;
}
const maintenance=async(units:string)=>(await trimWorkerLanesV1("/unused",undefined,{units,quotaBytes:1e12,say:()=>{}})).removed;

for(const end of ends)test(`an idle lane of somebody else that stood before the job stays untouched, end ${end}`,()=>job(async at=>{
 const theirs=at.lane("p0e15e"),untouched=snapshot(theirs),mine=at.own(mineId);
 at.run.onSpawn?.(4242);at.run.onOutput?.(Buffer.from(announcement(mineId)));
 const said=await ended(at,mine,end);untouched();
 for(const text of stood("p0e15e"))expect(said).toContain(text);
 expect(said).not.toContain("removed lane p0e15e");
 expect(await maintenance(mine.units)).toEqual([]);untouched();
},"check",["p0e15e"]),60000);

for(const end of ends)test(`a lane somebody else creates during the job and the job never announced stays untouched, end ${end}`,()=>job(async at=>{
 const mine=at.own(mineId);
 at.run.onSpawn?.(4242);at.run.onOutput?.(Buffer.from(announcement(mineId)));
 const theirs=at.lane("p0d0e5"),untouched=snapshot(theirs);
 const said=await ended(at,mine,end);untouched();
 expect(said).not.toContain("p0d0e5");
 expect(await maintenance(mine.units)).toEqual([]);untouched();
}),60000);

for(const end of ends)test(`the lane of another carried job running at the same time stays untouched, end ${end}`,()=>job(async at=>{
 const mine=at.own(mineId),heard:string[]=[],other=watchCarriedLaneV1({checkout:"/unused",units:mine.units,note:line=>heard.push(line)});
 at.run.onSpawn?.(4242);at.run.onOutput?.(Buffer.from(announcement(mineId)));
 const theirs=at.lane("p07e5a");other.push(announcement("p07e5a"));
 const untouched=snapshot(theirs),said=await ended(at,mine,end);untouched();
 expect(said).not.toContain("p07e5a");expect(heard).toEqual([]);
 expect(await maintenance(mine.units)).toEqual([]);untouched();
 expect(other.end().outcomes).toEqual([{kind:"removed",lane:"p07e5a"}]);expect(theirs.exists()).toBe(false);
}),60000);

for(const[own,neighbour]of[["p0a1b2","p0a1b2c"],["p0a1b2c","p0a1b2"]]as const)for(const end of ends)test(`a foreign lane ${neighbour} beside the job's ${own} stays untouched, end ${end}`,()=>job(async at=>{
 const theirs=at.lane(neighbour),untouched=snapshot(theirs),mine=at.own(own);
 at.run.onSpawn?.(4242);at.run.onOutput?.(Buffer.from(announcement(own)));
 const said=await ended(at,mine,end);untouched();
 for(const text of stood(neighbour))expect(said).toContain(text);
 expect(said).not.toMatch(new RegExp(`removed lane ${neighbour}(?![a-z0-9])`,"u"));
 expect(await maintenance(mine.units)).toEqual([]);untouched();
},"check",[neighbour]),60000);

for(const end of ends)test(`the job's idle first lane that somebody else took during the job stays untouched, end ${end}`,()=>job(async at=>{
 const first=at.own(mineId);
 at.run.onSpawn?.(4242);at.run.onOutput?.(Buffer.from(announcement(mineId)));
 const second=at.own("p3c4d5");at.run.onOutput?.(Buffer.from(announcement("p3c4d5")));
 enterLaneV1(first.units,mineId,undefined,["x"],"p",join(first.units,"person")).release();
 const built=()=>contents(first).filter(([path])=>!path!.endsWith(trim.carriedMark)),held=built();
 const said=await ended(at,second,end);
 for(const text of[`lane ${mineId} stays`,`Spur ${mineId} bleibt`])expect(said).toContain(text);
 const untouched=()=>{expect(first.exists()).toBe(true);expect(built()).toEqual(held);expect(existsSync(first.receipt)).toBe(false);expect(existsSync(join(first.base,trim.carriedMark))).toBe(false);};
 untouched();expect(await maintenance(first.units)).toEqual([]);untouched();
}),60000);
