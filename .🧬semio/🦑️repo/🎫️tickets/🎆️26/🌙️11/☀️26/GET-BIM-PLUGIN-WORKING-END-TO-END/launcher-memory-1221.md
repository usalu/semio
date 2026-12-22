# Launcher memory 2026-12-21: door killed by the warden (5.3 to 6.9 GB)

Runs: `20261222T045309418Z-40483-03fbsw` (door 40533, 6924 MB), `20261222T045406525Z-42003-yxh98t` (door 45218, 5318 MB); same pattern in `..045233302Z-39335-mk9isc` (6336 MB) and `..045553895Z-44902-mybylx` (6713 MB).

## Proven
1. Storing is not the cause. `🏛️sealed/📤️promotion/🟦️.ts:510-521` puts views of bytes the capture already holds, one at a time. "Storing N of M new file contents" counts files this process did not store in the last minute, not new contents (run 44902 prints it for unchanged entries).
2. The closure is small: about 5000 files, 50 MB of source, 4.4 MB manifest per entry. The 57 MB manifests in `~/.l/3f08/s` belong to checkout snapshots.
3. Captures leave memory behind that is released late. Real promotions of the live tree into an isolated scratch store, one process, stopped before validation: without a collection the footprint went 263, 269, 418, 446 MB and passed the 480 MB guard in the fifth; with `Bun.gc(true)` between promotions it stayed flat near 127 MB over 14 promotions (JS heap 70 to 170 MB in both). The trampoline runs the entries one after another in one process (`🚦️trampoline/🟦️.ts:206-210`, parallel 1 under a grant, `🎟️capacity/⚡️parallel/🟦️.ts:17`), up to several rounds.
4. Single steps, run alone on the 4976-file closure, peak below 400 MB and are reclaimed by a collection: capture walk, strict parse parent, syntax, export, schema and import checks, manifest text, storing input. A kernel canary child peaks near 150 MB.
5. The memory guard cannot see what the warden kills for. The warden charges the whole process tree (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts:544`), the guard samples only its own pid (`🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`, `freshPromotionGuardV1`: `port.footprint(process.pid)`).

## Unproven
- That item 3 alone reaches 5 to 7 GB. The measurement stopped at 500 MB by design.
- Run 40483 shows one promotion of its own before the kill, so accumulation over many promotions does not explain that run. The next step after its last line is the load check (child processes, counted by the warden, not by the guard). The warden records no per-process split, so door versus child is unknown. The door entry self-check children were not measured.
- At the kills only 0.5 to 1 GB of the 5 to 7 GB was resident; the rest was compressed or swapped.

## Fix (apply after the build)
Collect after every promotion, in the one function every promoter path calls. The test fails without it (checked against the current tree with `bun test`: expected 1 collection, received 0). Not run with the patch applied.

Not patched: item 5. The guard should sample the tree footprint with the warden's own exclusions; measure the door versus child split first (log both in the guard) before changing it.

```diff
--- a/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts
@@ -48,13 +48,17 @@
 }
 
 const generationStartsV1=new WeakMap<object,number>();
+/** 🧹️ Returns the memory of one promotion before the next begins: a capture and its checks leave hundreds of megabytes outside the JavaScript heap which the collector releases late, so a batch of promotions in one process adds them up.
+ * @see https://bun.com/docs/project/benchmarking#garbage-collection */
+export const releasePromotionMemoryV1=():void=>{(globalThis as{Bun?:{gc?:(force:boolean)=>void}}).Bun?.gc?.(true);};
+
 /** 🔁️ Promotes the live tree of a workspace to the sealed snapshot of the one entry, from LIVE code and without an invocation envelope: the front-door trampoline calls this when the tree drifted, so a bug or a half-finished edit in the promoter can only stop a promotion (the last good snapshot keeps running and the failure is reported) and can never stop a command, and a promoter that is itself fixed in the live tree is used the moment it is fixed (a sealed promoter could not heal itself). It captures like the compiler capture does (same closure, same file rows, same memo), then lets the store decide: re-check after the lock, parse, boot, publish.
  * @see ../🟦️.ts the store, ../📤️promotion/🟦️.ts the protocol, ../🚦️trampoline/🟦️.ts the caller */
 export async function promoteLiveTreeV1(root:string,entry:string,environment:Readonly<Record<string,string|undefined>>,write:(text:string)=>void,signal?:AbortSignal,options:Readonly<{stage?:boolean;generation?:NxAuthorizerReadSessionV1;isolatedStore?:string;current?:boolean;commandStartedMs?:number;workspaceSources?:boolean;step?:(name:string)=>void|Promise<void>;due?:()=>Promise<void>;summary?:boolean}>={}):Promise<SealedResolutionV1>{
  const workspace=resolve(root),roots=options.isolatedStore===undefined?{source:workspace,store:workspace}:isolatedSealedRootsV1(workspace,options.isolatedStore,options.stage===true),store=sealedEntryOfV1(roots.store,entry,undefined,roots.source),memo=nxAuthorizerMemoFileV1(nxAuthorizerMemoBaseV1(environment),workspace,entry,true);
  const generationStartedMs=options.generation===undefined?undefined:generationStartsV1.get(options.generation)??Date.now();
  if(options.generation!==undefined&&!generationStartsV1.has(options.generation))generationStartsV1.set(options.generation,generationStartedMs!);
- return withSealedCaptureSourceV1(workspace,signal??new AbortController().signal,async retained=>{
+ try{return await withSealedCaptureSourceV1(workspace,signal??new AbortController().signal,async retained=>{
  const capture=async(stop:AbortSignal,proven?:(path:string)=>Uint8Array|undefined):Promise<SealedCandidateV1>=>{
   const read=()=>captureNxAuthorizerSourcesV1(workspace,entry,stop,{...sealedCaptureOptionsV1(options.workspaceSources===true||retained!==undefined,memo),...proven?{proven}:{}}),captured=await(options.generation===undefined?read():withNxAuthorizerReadSessionV1(options.generation,read)),policy=closureSchema.definitions.Policy.const;
   const manifest=captured.manifest.sources,imports=nxAuthorizerCapturedImportsV1(workspace,captured);
@@ -74,7 +78,7 @@
   return{snapshot:Object.freeze({version:1 as const,root:workspace,entry,files:Object.freeze(files)}),...(kept.length?{held:kept}:{}),...(holes.length?{holes}:{}),...(stored?{structure:{directories:stored.directories,observations:stored.observations}}:{})};
  };
  return resolveSealedImplementationV1(workspace,store,{capture,loader:buildSourceClosureStreamLoaderV1,environment,...(signal?{signal}:{}),...(options.stage?{stage:true}:{}),...(options.current?{current:true}:{}),...(options.commandStartedMs!==undefined?{commandStartedMs:options.commandStartedMs}:{}),...(options.step?{step:options.step}:{}),...(options.due?{due:options.due}:{}),...(options.summary?{summary:true}:{}),...(generationStartedMs!==undefined?{generation:true,generationStartedMs}:{}),write});
- });
+ });}finally{releasePromotionMemoryV1();}
 }
 
 /** 🧪️ Moves the pointer of a candidate that {@link promoteLiveTreeV1} staged (`stage`), after the suites passed against it; `moved` when a peer promoted meanwhile. */
--- /dev/null
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🧪️tests/collection.json
@@ -0,0 +1 @@
+{"entry":"a.ts","source":"export const value = 1;","stopAt":"validate","collections":1}
--- /dev/null
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🧪️tests/collection.test.ts
@@ -0,0 +1,16 @@
+import {expect,test} from "bun:test";
+import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
+import {tmpdir} from "node:os";
+import {join} from "node:path";
+import {promoteLiveTreeV1} from "../🟦️.ts";
+import row from "./collection.json" with {type:"json"};
+
+test("a promotion that captured returns its memory before the next one starts",async()=>{
+ const root=mkdtempSync(join(tmpdir(),"semio-collect-")),store=mkdtempSync(join(tmpdir(),"semio-collect-store-")),gc=Bun.gc,reached:string[]=[];let collections=0;
+ try{
+  writeFileSync(join(root,row.entry),row.source);writeFileSync(join(root,"package.json"),JSON.stringify({name:"fixture",private:true,workspaces:[]}));
+  Bun.gc=force=>{if(force&&reached.includes(row.stopAt))collections++;return gc(force);};
+  await expect(promoteLiveTreeV1(root,row.entry,{...process.env},()=>{},AbortSignal.timeout(60000),{stage:true,isolatedStore:store,workspaceSources:true,step:name=>{reached.push(name);if(name===row.stopAt)throw Error("stop");}})).rejects.toThrow("stop");
+  expect(collections).toBe(row.collections);
+ }finally{Bun.gc=gc;rmSync(root,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
+},90000);
```
