import { expect, test } from "bun:test";
import { SupersedeGateV1, librarySupersedeTargetV1 } from "./🗑️generated/supersede-candidate.ts";
const defer = () => { let resolve!: () => void; const promise = new Promise<void>(r => { resolve = r; }); return { promise, resolve }; };
const tick = async () => { for (let i=0;i<30;i++) await Promise.resolve(); };

test("cancel a pending read-only capture promptly", async () => {
  const held=defer(), entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let result: boolean|undefined;
  gate.connect({ capture: async () => { entered.resolve(); await held.promise; return null; } });
  const first=gate.allow(abort.signal).then(value=>{result=value;});await entered.promise;abort.abort();await tick();
  const seen=result;held.resolve();await first;expect(seen).toBe(false);
});

test("cancel pending library store promptly while retaining exclusive mutation custody", async () => {
  const held=defer(),entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let result: boolean|undefined,captures=0,stores=0,saves=0,stored=false;
  gate.connect({capture:()=>{captures++;return librarySupersedeTargetV1({alive:()=>true,stored:()=>stored,store:async()=>{stores++;entered.resolve();await held.promise;stored=true;},wait:async()=>{},saveFile:async()=>{saves++;return true;}});}});
  const first=gate.allow(abort.signal).then(value=>{result=value;});await entered.promise;abort.abort();await tick();
  const seen=result, next=gate.allow();await tick();const count=captures,storeCount=stores;held.resolve();await first;const second=await next;
  expect(seen).toBe(false);expect(second).toBe(false);expect(count).toBe(1);expect(storeCount).toBe(1);expect(saves).toBe(0);
  await tick(); expect(await gate.allow()).toBe(true);
});

test("cancel library polling promptly without another store", async () => {
 const waiting=defer(),entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let result: boolean|undefined,stores=0;
 gate.connect({capture:()=>librarySupersedeTargetV1({alive:()=>true,stored:()=>false,store:async()=>{stores++;},wait:()=>{entered.resolve();return waiting.promise;},saveFile:async()=>false})});
 const first=gate.allow(abort.signal).then(value=>{result=value;});await entered.promise;abort.abort();await tick();const seen=result;waiting.resolve();await first;expect(seen).toBe(false);expect(stores).toBe(1);
});


test("cancel a pending current-owner read and consume its late error", async () => {
 let reject!: (reason: Error) => void; const held = new Promise<boolean>((_, fail) => { reject=fail; });
 const entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let result:boolean|undefined;
 gate.connect({capture:()=>({name:null,alive:()=>true,current:()=>{entered.resolve();return held;},atRisk:async()=>false,save:async()=>"saved"})});
 const first=gate.allow(abort.signal).then(value=>{result=value;});await entered.promise;abort.abort();await tick();expect(result).toBe(false);reject(Error("late read"));await first;await tick();
});

test("late failed store keeps fence until settlement and is consumed", async () => {
 let reject!: (reason: Error) => void;const held=new Promise<void>((_,fail)=>{reject=fail;});const entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let captures=0;
 gate.connect({capture:()=>{captures++;return librarySupersedeTargetV1({alive:()=>true,stored:()=>false,store:()=>{entered.resolve();return held;},wait:async()=>{},saveFile:async()=>false});}});
 const first=gate.allow(abort.signal);await entered.promise;abort.abort();expect(await first).toBe(false);expect(await gate.allow()).toBe(false);expect(captures).toBe(1);reject(Error("late store"));await tick();
});

test("explicit save retains custody after abort until save settles", async () => {
 const held=defer(),entered=defer(),gate=new SupersedeGateV1(),abort=new AbortController();let captures=0,settled=false;
 gate.connect({capture:()=>{captures++;return {name:null,alive:()=>true,current:()=>true,atRisk:async()=>true,save:async()=>{entered.resolve();await held.promise;return "saved";}};}});
 gate.subscribe(()=>{const prompt=gate.current();if(prompt&&!prompt.saving)queueMicrotask(()=>prompt.answer("save"));});
 const first=gate.allow(abort.signal).then(value=>{settled=true;return value;});await entered.promise;abort.abort();await tick();expect(settled).toBe(false);expect(await gate.allow()).toBe(false);expect(captures).toBe(1);held.resolve();expect(await first).toBe(false);
});
