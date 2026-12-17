import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { SelectedFileOperationsV1 } from "./selected-file-operation-candidate";
import { selectedFileDispatchV1, scheduleSelectedReplacementV1 } from "./selected-file-dispatch-candidate";
import { makeEffectDispatchOne } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";

test("selected typed dispatch binds exact committed folder replacement", async () => {
 const fixture = await Bun.file(new URL("./selected-file-dispatch.json", import.meta.url)).json();
 const schema = await Bun.file(new URL("./selected-file-dispatch.schema.json", import.meta.url)).json();
 const validate = new Ajv2020({strict:true}).compile(schema);
 expect(validate(fixture)).toBe(true);
 for (const row of fixture.cases) {
  const registry = new SelectedFileOperationsV1(4);
  const plugin = {}; let saved = 0, calls = 0, current = true;
  const entry = {plugin,session:{instanceId:7},persistence:{published:async()=>{saved++;}}};
  const entries = new Map([["folder",entry]]);
  const session = {pluginId:"example",instanceId:7,app:{id:"example.editor",windowKinds:[{id:"main"}],commands:[{id:"importSvg"}],modes:[]},viewState:{activeModeId:"editor",activeWindowKindId:"main",windowId:"main"}} as unknown as Parameters<typeof makeEffectDispatchOne>[1];
  const host = {handle:{handleCommand:async()=>{calls++;return {output:{operationId:"19",generation:"7"},requestedEffects:[]};}}} as unknown as Parameters<typeof makeEffectDispatchOne>[0];
  const args = [host,session,async()=>{},()=>current,()=>session.viewState] as unknown as Parameters<typeof makeEffectDispatchOne>;
  if(row.selected) await selectedFileDispatchV1(registry,entries,plugin,7,()=>current,args)("importSvg",{payload:"<svg/>"});
  if(row.entry==="replaced") entries.set("folder",{...entry});
  current=row.current;
  const clock=Date.now;
  try { Date.now=()=>clock()+(row.elapsedMs??0); await scheduleSelectedReplacementV1(registry,entries,plugin,7,{operation:row.token==="match"?19n:20n,generation:7n},row.loaded,()=>current,()=>{throw Error("persistence failed")}); }
  finally { Date.now=clock; }
  expect(saved,row.id).toBe(Number(row.save));
  expect(calls,row.id).toBe(Number(row.selected));
 }
});

test("an earlier committed effect waits without blocking the admitting response", async () => {
 const registry = new SelectedFileOperationsV1(4), plugin = {};
 let saved = 0, release!: (value: {output: {operationId: string; generation: string}; requestedEffects: never[]}) => void;
 const entry = {plugin,session:{instanceId:7},persistence:{published:async()=>{saved++;}}};
 const entries = new Map([["folder",entry]]);
 const session = {pluginId:"example",instanceId:7,app:{id:"example.editor",windowKinds:[{id:"main"}],commands:[{id:"importSvg"}],modes:[]},viewState:{activeModeId:"editor",activeWindowKindId:"main",windowId:"main"}} as unknown as Parameters<typeof makeEffectDispatchOne>[1];
 const host = {handle:{handleCommand:()=>new Promise(resolve=>{release=resolve;})}} as unknown as Parameters<typeof makeEffectDispatchOne>[0];
 let applied = false;
 const args = [host,session,async()=>{applied=true;},()=>true,()=>session.viewState] as unknown as Parameters<typeof makeEffectDispatchOne>;
 const dispatch = selectedFileDispatchV1(registry,entries,plugin,7,()=>true,args)("importSvg",{payload:"<svg/>"});
 const effect = scheduleSelectedReplacementV1(registry,entries,plugin,7,{operation:19n,generation:7n},true,()=>true,()=>{throw Error("persistence failed")});
 expect(saved).toBe(0);
 release({output:{operationId:"19",generation:"7"},requestedEffects:[]});
 await dispatch; await effect;
 expect(applied).toBe(true); expect(saved).toBe(1);
 await scheduleSelectedReplacementV1(registry,entries,plugin,7,{operation:19n,generation:7n},true,()=>true,()=>{});
 expect(saved).toBe(1);
});

test("lifecycle, unrelated pending admissions and duplicate tokens stay bounded", async () => {
 const plugin = {}, registry = new SelectedFileOperationsV1(4), known = {}, later = {};
 registry.begin(plugin,7,known,()=>true)!.finish({operation:19n,generation:7n});
 const pending=registry.begin(plugin,7,later,()=>true)!;
 expect(await registry.claim(plugin,7,{operation:19n,generation:7n})).toBe(known);
 const waiting=registry.claim(plugin,7,{operation:20n,generation:7n});
 registry.retire(plugin,7,20n);
 pending.finish({operation:20n,generation:7n});
 expect(await waiting).toBe(later);
 const cancelled=registry.begin(plugin,7,{},()=>true)!;
 registry.retire(plugin,7,21n);
 cancelled.finish({operation:21n,generation:7n});
 expect(await registry.claim(plugin,7,{operation:21n,generation:7n})).toBeUndefined();
 const rejected=registry.begin(plugin,7,{},()=>true)!;
 rejected.finish();
 expect(await registry.claim(plugin,7,{operation:22n,generation:7n})).toBeUndefined();
 registry.begin(plugin,7,{},()=>true)!.finish({operation:23n,generation:7n});
 registry.begin(plugin,7,{},()=>true)!.finish({operation:23n,generation:7n});
 expect(await registry.claim(plugin,7,{operation:23n,generation:7n})).toBeUndefined();
 const bounded=new SelectedFileOperationsV1(1), orphan=bounded.begin(plugin,7,{},()=>true)!;
 bounded.retire(plugin,7,1n); bounded.retire(plugin,7,2n);
 expect(()=>orphan.finish({operation:3n,generation:7n})).toThrow("selected-file.completion-capacity");
 const collision=new SelectedFileOperationsV1(2), accepted={};
 collision.begin(plugin,7,accepted,()=>true)!.finish({operation:24n,generation:7n});
 const unknown=collision.begin(plugin,7,{},()=>true)!;
 expect(await collision.claim(plugin,7,{operation:24n,generation:7n})).toBe(accepted);
 expect(()=>unknown.finish({operation:24n,generation:7n})).toThrow("selected-file.duplicate-operation");
});

test("advancing the timer clock cannot expire a live accepted operation", async () => {
 const original = globalThis.setTimeout, callbacks: Array<()=>void> = [];
 globalThis.setTimeout = ((callback: ()=>void) => {callbacks.push(callback); return 1;}) as unknown as typeof setTimeout;
 try {
  const registry = new SelectedFileOperationsV1(1), plugin = {}, owner = {};
  registry.begin(plugin,7,owner,()=>true)!.finish({operation:19n,generation:7n});
  for (const callback of callbacks) callback();
  expect(callbacks).toHaveLength(0);
  expect(await registry.claim(plugin,7,{operation:19n,generation:7n})).toBe(owner);
 } finally { globalThis.setTimeout=original; }
});
