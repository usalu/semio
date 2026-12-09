/** 🩺️ Contract: a worker whose compiler offer broke (the toolchain moved or was updated) is not ready only until the compiler is found again: the machine is detected anew at most every interval and a whole offer ends the worker's run so it joins with the new identity; a whole offer stays ready without any detection.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {createCompilerWatchV1} from "../🟦️.ts";
import type {OffloadWorkerOfferV1} from "../../../🚀️offload/🧰️toolchain/🟦️.ts";

const offer=(path:string,targets:number):OffloadWorkerOfferV1=>({tools:{rustc:{path,readable:["/sys"]}},toolchain:{targets:Array.from({length:targets},(_,index)=>`t${index}`)},properties:[]} as unknown as OffloadWorkerOfferV1);

test("a whole offer is ready and never detected again",()=>{
 let detected=0;
 const ready=createCompilerWatchV1(offer("/a/rustc",1),{exists:()=>true,detect:()=>{detected++;return undefined;},changed:()=>{throw Error("no");}});
 expect([ready(),ready(),ready()]).toEqual([true,true,true]);
 expect(detected).toBe(0);
});

test("a vanished compiler is detected again once per interval, a whole offer found then runs changed, nothing found keeps the worker not ready",()=>{
 const present=new Set<string>(["/a/rustc"]);let clock=0,detected=0,changed=0,found:OffloadWorkerOfferV1|undefined;
 const ready=createCompilerWatchV1(offer("/a/rustc",1),{exists:path=>present.has(path),now:()=>clock,recheckMilliseconds:1000,detect:()=>{detected++;return found;},changed:()=>{changed++;}});
 expect(ready()).toBe(true);
 present.delete("/a/rustc");
 expect(ready()).toBe(false);expect(detected).toBe(1);expect(changed).toBe(0);
 clock=500;expect(ready()).toBe(false);expect(detected).toBe(1);
 clock=1500;expect(ready()).toBe(false);expect(detected).toBe(2);expect(changed).toBe(0);
 present.add("/b/rustc");found=offer("/b/rustc",2);clock=3000;
 expect(ready()).toBe(false);expect(detected).toBe(3);expect(changed).toBe(1);
});

test("an offer without any target is not ready, as one whose tool is gone",()=>{
 const ready=createCompilerWatchV1(offer("/a/rustc",0),{exists:()=>true,detect:()=>undefined,changed:()=>undefined});
 expect(ready()).toBe(false);
 expect(createCompilerWatchV1(undefined,{exists:()=>true,detect:()=>undefined,changed:()=>undefined})()).toBe(false);
});
