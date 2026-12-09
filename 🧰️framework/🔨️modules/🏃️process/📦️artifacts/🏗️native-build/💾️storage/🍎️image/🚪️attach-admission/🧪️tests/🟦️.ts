/** 🚪️ Tests for the machine-wide attach admission: one attach at a time across processes (measured by an independent sweep over the log), a cancelled wait never runs its body, a cancelled holder frees the slot and a wait past its bound is the typed lease timeout that names the holder. */
import{afterAll,beforeAll,expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{ResourceLeaseTimeoutErrorV1}from"../../../../../../🔒️leases/🟦️.ts";
import{classifyLeaseResourceV1,readLeaseOrderPolicyV1}from"../../../../../../🔒️leases/🧭️order/🟦️.ts";
import authored from"../../../../../../🔒️leases/🧭️order/🔣️policy.json";
import schema from"../🧬️schema/🔣️.json";
import{activeScriptProcessWaitsV1}from"../../../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{admitNativeImageAttachRunnerV1,NativeImageAttachDeadlineErrorV1,nativeImageAttachCommandV1,withNativeImageAttachAdmissionV1}from"../🟦️.ts";
const protocol=schema.definitions.Protocol.const;
let directory="";
beforeAll(()=>{directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-attach-admission-")));});
afterAll(()=>{rmSync(directory,{recursive:true,force:true});});
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const never=()=>new AbortController().signal;

test("only the attach verb of diskutil is queued, every other image tool call is not",()=>{
 expect(nativeImageAttachCommandV1("/usr/sbin/diskutil",["image","attach","--nobrowse","/i"])).toBe(true);
 expect(nativeImageAttachCommandV1("/usr/sbin/diskutil",["image","info","/i"])).toBe(false);
 expect(nativeImageAttachCommandV1("/usr/bin/hdiutil",["info","-plist"])).toBe(false);
 expect(nativeImageAttachCommandV1("/usr/bin/hdiutil",["detach","/dev/disk4"])).toBe(false);
 expect(nativeImageAttachCommandV1("/usr/sbin/diskutil",["apfs","list"])).toBe(false);
});

test("the attach slot is a declared machine-scoped ground class of the lock order, in both languages",()=>{
 const live=readLeaseOrderPolicyV1(authored),row=classifyLeaseResourceV1(live,protocol.resource);
 expect(row.id).toBe("native-image-attach");
 expect(row.ground?.reason.en.length).toBeGreaterThan(40);expect(row.ground?.reason.de.length).toBeGreaterThan(40);
 expect(protocol.owners).toBe(1);
});

test("four concurrent attaches of one process run one after the other",async()=>{
 let running=0,peak=0,ran=0;
 await Promise.all([0,1,2,3].map(()=>withNativeImageAttachAdmissionV1({signal:never(),directory},async()=>{running++;peak=Math.max(peak,running);await pause(25);ran++;running--;})));
 expect(peak).toBe(1);expect(ran).toBe(4);
});

test("three processes share one slot: the independent sweep over their log finds no instant with two holders",async()=>{
 const log=join(directory,"holders.log");writeFileSync(log,"");
 const exits=await Promise.all([0,1,2].map(()=>new Promise<number|null>(done=>{const child=spawn(process.execPath,[join(import.meta.dir,"🏃️child.ts"),directory,log,"250"],{stdio:"ignore"});child.once("close",code=>done(code));})));
 expect(exits).toEqual([0,0,0]);
 const python=testPythonV1();
 if(!python)throw Error("Python required by the attach admission oracle");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),log],{encoding:"utf8"});
 expect(result.status).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual({peak:1,ran:3});
 expect(readFileSync(log,"utf8").trim().split("\n").length).toBe(6);
},120000);

test("a cancelled wait never runs its body and leaves the holder and the next arrival untouched",async()=>{
 let release!:()=>void,ranSecond=false,ranThird=false;
 const first=withNativeImageAttachAdmissionV1({signal:never(),directory},()=>new Promise<void>(done=>{release=done;}));
 await pause(100);
 const stop=new AbortController(),second=withNativeImageAttachAdmissionV1({signal:stop.signal,directory},async()=>{ranSecond=true;});
 const settled=second.then(()=>"ran",()=>"cancelled");
 await pause(100);stop.abort(new Error("stop"));
 expect(await settled).toBe("cancelled");expect(ranSecond).toBe(false);
 const third=withNativeImageAttachAdmissionV1({signal:never(),directory},async()=>{ranThird=true;});
 await pause(100);expect(ranThird).toBe(false);
 release();await first;await third;expect(ranThird).toBe(true);
});

test("a holder cancelled inside its attach frees the slot at once and its failure is the one the caller sees",async()=>{
 const stop=new AbortController();
 const held=withNativeImageAttachAdmissionV1({signal:stop.signal,directory},()=>new Promise<void>((_,fail)=>{stop.signal.addEventListener("abort",()=>fail(new Error("attach cancelled")),{once:true});}));
 await pause(100);stop.abort();
 await expect(held).rejects.toThrow("attach cancelled");
 let ran=false;await withNativeImageAttachAdmissionV1({signal:never(),directory,waitMilliseconds:5000},async()=>{ran=true;});expect(ran).toBe(true);
});

test("a wait past its bound is the typed lease timeout that names the resource and tells its wait in both languages",async()=>{
 let release!:()=>void;
 const first=withNativeImageAttachAdmissionV1({signal:never(),directory},()=>new Promise<void>(done=>{release=done;}));
 await pause(100);
 const error=await withNativeImageAttachAdmissionV1({signal:never(),directory,waitMilliseconds:400},async()=>undefined).then(()=>undefined,failure=>failure);
 expect(error).toBeInstanceOf(ResourceLeaseTimeoutErrorV1);
 const timeout=error as ResourceLeaseTimeoutErrorV1;
 expect(timeout.resource).toBe(protocol.resource);expect(timeout.texts.en).toContain(protocol.resource);expect(timeout.texts.de.length).toBeGreaterThan(20);
 release();await first;
});

test("a wait bound beyond the declared one is refused and a larger request is clamped to the declared bound",async()=>{
 await expect(withNativeImageAttachAdmissionV1({signal:never(),directory,waitMilliseconds:0},async()=>undefined)).rejects.toThrow("Bounded native image attach admission required");
 let ran=false;await withNativeImageAttachAdmissionV1({signal:never(),directory,waitMilliseconds:protocol.waitMilliseconds*10},async()=>{ran=true;});expect(ran).toBe(true);
});

test("the wrapped runner queues its attach calls only: a tool call passes while the slot is held and the attach waits for it",async()=>{
 let release!:()=>void;const order:string[]=[];
 const first=withNativeImageAttachAdmissionV1({signal:never(),directory},()=>new Promise<void>(done=>{release=done;}));
 await pause(100);
 const run=admitNativeImageAttachRunnerV1(async(program,args)=>{order.push(program+" "+args[0]);return "ok";},{signal:never(),directory});
 expect(await run("/usr/bin/hdiutil",["info","-plist"])).toBe("ok");
 const attach=run("/usr/sbin/diskutil",["image","attach","/i"]);
 await pause(150);expect(order).toEqual(["/usr/bin/hdiutil info"]);
 release();await first;expect(await attach).toBe("ok");
 expect(order).toEqual(["/usr/bin/hdiutil info","/usr/sbin/diskutil image"]);
});

test("an attach that never ends is aborted at its hold bound, frees the slot for the next attach and is the typed bilingual deadline",async()=>{
 let seen:AbortSignal|undefined,ranNext=false;
 const hung=withNativeImageAttachAdmissionV1({signal:never(),directory,holdMilliseconds:200,graceMilliseconds:50},signal=>{seen=signal;return new Promise<void>(()=>undefined);});
 const error=await hung.then(()=>undefined,failure=>failure);
 expect(error).toBeInstanceOf(NativeImageAttachDeadlineErrorV1);
 const typed=error as NativeImageAttachDeadlineErrorV1;
 expect(typed.holdMilliseconds).toBe(200);expect(typed.texts.en).toContain("0.2 s");expect(typed.texts.de).toContain("0,2 s");
 expect(seen?.aborted).toBe(true);expect(seen?.reason).toBe(typed);
 await withNativeImageAttachAdmissionV1({signal:never(),directory,waitMilliseconds:5000},async()=>{ranNext=true;});
 expect(ranNext).toBe(true);
});

test("an attach that ends on the abort of its hold bound is still reported as the deadline, not as the cancellation it saw",async()=>{
 const error=await withNativeImageAttachAdmissionV1({signal:never(),directory,holdMilliseconds:150,graceMilliseconds:2000},signal=>new Promise<void>((_,fail)=>{signal.addEventListener("abort",()=>fail(new Error("child killed")),{once:true});})).then(()=>undefined,failure=>failure);
 expect(error).toBeInstanceOf(NativeImageAttachDeadlineErrorV1);
});

test("an attach that ends inside its hold bound keeps its value and its own failure",async()=>{
 expect(await withNativeImageAttachAdmissionV1({signal:never(),directory,holdMilliseconds:2000},async()=>"mounted")).toBe("mounted");
 await expect(withNativeImageAttachAdmissionV1({signal:never(),directory,holdMilliseconds:2000},async()=>{throw new Error("attach failed");})).rejects.toThrow("attach failed");
});

test("a hold bound beyond the declared one is clamped and the wrapped runner hands its attach the signal that the hold bound aborts",async()=>{
 const signals:(AbortSignal|undefined)[]=[];
 const run=admitNativeImageAttachRunnerV1(async(_program,_args,signal)=>{signals.push(signal);return "ok";},{signal:never(),directory,holdMilliseconds:protocol.holdMilliseconds*10});
 expect(await run("/usr/sbin/diskutil",["image","attach","/i"])).toBe("ok");
 expect(await run("/usr/bin/hdiutil",["info","-plist"])).toBe("ok");
 expect(signals[0]).toBeInstanceOf(AbortSignal);expect(signals[1]).toBeUndefined();
});
test("an attach is a declared wait for as long as its body runs on diskutil, so the grant of its holder can lend the reservation, and the wait ends with the slot",async()=>{
 const seen:number[]=[];
 const before=activeScriptProcessWaitsV1();
 await withNativeImageAttachAdmissionV1({signal:never(),directory},async()=>{seen.push(activeScriptProcessWaitsV1());await pause(20);seen.push(activeScriptProcessWaitsV1());});
 expect(seen).toEqual([before+1,before+1]);
 expect(activeScriptProcessWaitsV1()).toBe(before);
 await expect(withNativeImageAttachAdmissionV1({signal:never(),directory},async()=>{throw new Error("refused");})).rejects.toThrow("refused");
 expect(activeScriptProcessWaitsV1()).toBe(before);
});
