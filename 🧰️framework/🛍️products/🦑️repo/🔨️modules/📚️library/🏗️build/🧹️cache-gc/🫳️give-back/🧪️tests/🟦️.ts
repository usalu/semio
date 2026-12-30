/** 🫳️ Contract: after a clean-up one mounted cache image gives its freed blocks back online. Doubles only: no disk tool runs, nothing is attached or detached.
 * @see ../🧬️schema/🔣️.json
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import type {NativeImageKickPortV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts";
import {giveBackKickV1,giveBackChoiceV1,giveBackVerdictV1,giveImageSpaceBackV1,realGiveBackPortsV1,reportImageSpaceBackV1,type GiveBackFactsV1,type GiveBackPortsV1} from "../🟦️.ts";
import {acquireQueuedResourceLease,acquireResourceLease,resourceLeasePathV1,resourceQueueTicketV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",G=1073741824,facts:GiveBackFactsV1={allocatedBytes:25*G,mounted:true,inside:{capacityBytes:32*G,usedBytes:4*G,hostFreeBytes:12*G}};
type Fault="meagre"|"ensure"|"kick"|"ineffective"|"busy"|"gone"|"abort"|"queued"|"queued-under-lease"|"waiter-at-ensure"|"waiter-at-kick"|"host-fell"|"two";
function machine(fault?:Fault,platform="darwin"){
 const log:string[]=[],control=new AbortController(),learned={failures:0,until:0};let allocated=25*G,measured=0,waiter=fault==="queued",leased=false;
 const port:NativeImageKickPortV1={
  ensure:async()=>{log.push("ensure");if(fault==="waiter-at-ensure")waiter=true;if(fault==="ensure")throw Error("addVolume refused\nsecond line");},
  kick:async()=>{log.push("kick");if(fault==="waiter-at-kick")waiter=true;if(fault==="kick")throw Error("mount refused");if(fault!=="ineffective")allocated=fault==="meagre"?25*G-G/2:5*G;if(fault==="abort")control.abort(Error("cancelled"));},
  allocatedBytes:()=>allocated,
  dispose:async()=>{log.push("dispose");},
 };
 const ports:GiveBackPortsV1={platform,images:()=>[{partition:"dependencies",directory:"/w/d"},{partition:"products",directory:"/w/p"}],
  measure:image=>{
   if(image.partition==="products")return fault==="two"?{allocatedBytes:log.includes("kick")?5*G:23*G,mounted:true,inside:{capacityBytes:24*G,usedBytes:G,hostFreeBytes:12*G}}:{allocatedBytes:3*G,mounted:false};
   const again=measured++>0;
   if(fault==="gone"&&again)return{allocatedBytes:25*G,mounted:false};
   if(fault==="host-fell"&&again)return{...facts,inside:{...facts.inside!,hostFreeBytes:9.5*G}};
   return{...facts,allocatedBytes:allocated};
  },
  waiting:()=>waiter||fault==="queued-under-lease"&&leased,
  backedOffUntil:()=>0,failures:()=>learned.failures,backOff:(image,until,failures)=>{learned.failures=failures;learned.until=until;log.push("backOff "+image.partition+" "+(until>1000));},now:()=>1000,
  lease:async image=>{log.push("lease");leased=true;if(fault==="two")log.push(image.partition);return fault==="busy"?undefined:()=>{log.push("release");};},
  port:image=>{if(fault==="two")log.push("port "+image.partition);return port;},sleep:async()=>{}};
 const progress:string[]=[],run=(dryRun=false)=>giveImageSpaceBackV1("/w",{signal:control.signal,dryRun,progress:(partition,done,total)=>progress.push(partition+" "+done+"/"+total)},ports);
 return{log,progress,run,learned};
}

test("the corpus is schema-valid and the choice equals the independent Python model",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Corpus"});
 expect(validate(corpus),JSON.stringify(validate.errors)).toBe(true);
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(corpus),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 corpus.cases.forEach((row,index)=>{
  expect(giveBackChoiceV1(corpus.rule,row.rows as never)??null,row.name).toBe(row.choice);
  expect<readonly string[]>(row.rows.map(one=>giveBackVerdictV1(corpus.rule,one as never)),row.name).toEqual(row.rows.map(one=>one.verdict));
  expect(model[index],row.name).toEqual({choice:row.choice,verdicts:row.rows.map(one=>one.verdict)});
 });
});

test("every image is measured in both languages before the due one is kicked",async()=>{
 const one=machine(),lines=(await one.run()).split("\n");
 expect(one.log).toEqual(["lease","ensure","kick","dispose","release"]);
 expect(one.progress).toEqual(["dependencies 0/3","dependencies 1/3","dependencies 2/3","dependencies 3/3"]);
 expect(lines).toHaveLength(3);
 expect(lines[0]).toMatch(/^Image dependencies: file 25.*, used inside 4.*, slack 21.*: gives back now \/ Image dependencies: Datei 25.*, innen belegt 4.*, Lücke 21.*: gibt jetzt zurück$/u);
 expect(lines[1]).toMatch(/^Image products: file 3.*, used inside \?, slack \?: not mounted, not measured \/ /u);
 expect(lines[2]).toMatch(/^Image dependencies before -> after: file 25.* -> 5.*, used inside 4.* -> 4.*, free on the host 12.* -> 12.*, 20.* given back \/ Image dependencies vorher -> nachher: Datei 25.* -> 5.*, innen belegt .*, frei auf dem Host .*, 20.* zurückgegeben$/u);
});

test("another system, a busy image, a vanished mount and a dry run touch nothing",async()=>{
 const other=machine(undefined,"linux");expect(await other.run()).toContain("only macOS");expect(other.log).toEqual([]);
 const busy=machine("busy");expect(await busy.run()).toContain("is busy");expect(busy.log).toEqual(["lease"]);
 const gone=machine("gone");expect(await gone.run()).toContain("no longer mounted");expect(gone.log).toEqual(["lease","release"]);
 const dry=machine(),said=await dry.run(true);expect(said).toContain("slack 21");expect(said).toContain("Would give back");expect(dry.log).toEqual([]);
});

test("a refused command and an ineffective kick are lines, not failures, and back the image off",async()=>{
 for(const fault of ["ensure","kick"] as const){
  const one=machine(fault),line=await one.run();
  expect(line).toContain("gave nothing back");expect(line).not.toContain("second line");
  expect(one.log.slice(-3)).toEqual(["dispose","backOff dependencies true","release"]);
 }
 const useless=machine("ineffective");expect(await useless.run()).toContain("no effect");expect(useless.log).toContain("backOff dependencies true");
});

test("an image whose kick had no effect waits 1, 6, 24 and then 168 hours, a kick that works forgets it, and a refused command does not count",async()=>{
 const one=machine("ineffective"),seen:number[]=[];
 for(let kick=0;kick<5;kick++){const line=await one.run();seen.push((one.learned.until-1000)/3600000);expect(line).toContain("left alone for "+seen.at(-1)+" h");expect(one.learned.failures).toBe(kick+1);}
 expect(seen).toEqual([1,6,24,168,168]);
 const works=machine();works.learned.failures=3;await works.run();expect(works.learned).toEqual({failures:0,until:0});
 const refused=machine("kick");refused.learned.failures=2;await refused.run();expect(refused.learned).toEqual({failures:2,until:1000+3600000});
});

test("a kick that gave back little of its slack waits like one without effect, a worthwhile one resets, as the rows of the machines and the Python model say",async()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),"kicks"],{input:JSON.stringify(corpus),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as string[];
 corpus.kicks.forEach((row,index)=>{
  expect(giveBackKickV1({effective:row.effective,slackBytes:row.beforeBytes-row.usedBytes,givenBytes:row.givenBytes}),row.name).toBe(row.expected as never);
  expect(model[index],row.name).toBe(row.expected);
 });
 const one=machine("meagre"),first=await one.run();
 expect(first).toContain("gave back little");expect(first).toContain("nicht");expect(one.learned).toEqual({failures:1,until:1000+3600000});
 await one.run();expect(one.learned.failures).toBe(2);expect(one.learned.until).toBe(1000+6*3600000);
});

test("one image per run: of two due ones only the larger slack is leased and kicked",async()=>{
 const one=machine("two"),said=await one.run();
 expect(one.log).toEqual(["lease","products","port products","ensure","kick","dispose","release"]);
 expect(said).toContain("Image dependencies: file 25");expect(said).toContain("due, one image per run");
});

test("a waiter before the start, or a host that fell below the minimum, starts nothing",async()=>{
 const early=machine("queued");expect(await early.run()).toContain("nothing started");expect(early.log).toEqual([]);
 const under=machine("queued-under-lease");expect(await under.run()).toContain("nothing started");expect(under.log).toEqual(["lease","release"]);
 const low=machine("host-fell"),said=await low.run();expect(said).toContain("not started below 10");expect(said).toContain("unter 10");expect(low.log).toEqual(["lease","release"]);
});

test("a waiter between two steps ends the kick: the own volume is removed, then the lease goes",async()=>{
 const before=machine("waiter-at-ensure"),first=await before.run();
 expect(before.log).toEqual(["lease","ensure","dispose","release"]);expect(first).toContain("stopped and the own volume removed");expect(first).toContain("before -> after");
 const after=machine("waiter-at-kick");expect(await after.run()).toContain("stopped");
 expect(after.log).toEqual(["lease","ensure","kick","dispose","release"]);
});

test("as the clean-up runs it a broken machine or a busy image is a line, never a failure, and only cancellation throws",async()=>{
 const lines:string[]=[],write=(line:string)=>{lines.push(line);},signal=new AbortController().signal;
 const broken={get platform():string{throw Error("no platform\nmore");}} as unknown as GiveBackPortsV1;
 await reportImageSpaceBackV1("/w",{signal,dryRun:false},write,broken);
 expect(lines.at(-1)).toContain("gave nothing back: no platform");expect(lines.at(-1)).not.toContain("more");
 const control=new AbortController();control.abort(Error("cancelled"));
 await expect(reportImageSpaceBackV1("/w",{signal:control.signal,dryRun:false},write,broken)).rejects.toThrow("cancelled");
 expect(lines).toHaveLength(1);
});

test("cancellation disposes, releases and throws",async()=>{
 const one=machine("abort");
 await expect(one.run()).rejects.toThrow("cancelled");
 expect(one.log).toEqual(["lease","ensure","kick","dispose","release"]);
});

test("the real ports measure only the file of an unmounted image and run no tool",()=>{
 const directory=mkdtempSync(join(tmpdir(),"give-back-")),image={partition:"dependencies",directory},ports=realGiveBackPortsV1(directory);
 try{
  expect(ports.measure(image)).toBeUndefined();
  mkdirSync(join(directory,"m"));writeFileSync(join(directory,"fixed.dmg"),"x");
  expect(ports.measure(image)).toMatchObject({mounted:false});expect(ports.measure(image)?.inside).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the real lease shares the image with its users, keeps reclaim and retirement out and lets one kick in at a time",async()=>{
 const root=mkdtempSync(join(tmpdir(),"give-back-")),directory=join(root,"d"),image={partition:"dependencies",directory},signal=new AbortController().signal;
 mkdirSync(directory);
 process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=join(root,"registry");
 const ports=realGiveBackPortsV1(root),take=(mode:"shared"|"exclusive")=>acquireResourceLease({directory:repositoryLeaseDirectoryV1(root),resource:"native-fixed-image:"+directory,mode,signal,timeoutMs:0});
 try{
  const writer=await take("exclusive");
  expect(await ports.lease(image,signal)).toBeUndefined();
  writer.release();
  const release=await ports.lease(image,signal);
  expect(release).toBeDefined();
  await expect(take("exclusive")).rejects.toThrow("timed out");
  (await take("shared")).release();
  expect(await ports.lease(image,signal)).toBeUndefined();
  release!();
  (await take("exclusive")).release();
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

for(const[kind,wait]of[["queued",(options:Parameters<typeof acquireResourceLease>[0])=>acquireQueuedResourceLease({...options,owner:"give-back-waiter"})],["unqueued",acquireResourceLease]] as const)test(`the real waiter probe sees a ${kind} exclusive request behind the own shared lease`,async()=>{
 const root=mkdtempSync(join(tmpdir(),"give-back-")),directory=join(root,"d"),image={partition:"dependencies",directory},signal=new AbortController().signal;
 mkdirSync(directory);
 process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=join(root,"registry");
 try{
  const ports=realGiveBackPortsV1(root),release=(await ports.lease(image,signal))!;
  expect(ports.waiting(image)).toBe(false);
  const writer=wait({directory:repositoryLeaseDirectoryV1(root),resource:"native-fixed-image:"+directory,mode:"exclusive",signal,timeoutMs:20000});
  const started=Date.now();
  while(!ports.waiting(image)&&Date.now()-started<8000)await new Promise(done=>setTimeout(done,100));
  const seen=ports.waiting(image);
  release();
  (await writer).release();
  expect(seen).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

test("the real waiter probe sees a writer at the head of the queue that has published nothing but its ticket",()=>{
 const root=mkdtempSync(join(tmpdir(),"give-back-")),directory=join(root,"d"),image={partition:"dependencies",directory};
 process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=join(root,"registry");
 try{
  const ports=realGiveBackPortsV1(root),queue=resourceLeasePathV1(repositoryLeaseDirectoryV1(root),"native-fixed-image:"+directory).replace(/\.sqlite$/u,".queue");
  mkdirSync(queue,{recursive:true});
  const ticket=(mode:"exclusive",owner:string)=>writeFileSync(join(queue,resourceQueueTicketV1({arrivedAtMs:Date.now(),pid:process.ppid,owner})),JSON.stringify({version:1,pid:process.ppid,mode,sharedCohort:false}));
  expect(ports.waiting(image)).toBe(false);
  ticket("exclusive","writer");
  expect(ports.waiting(image)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
