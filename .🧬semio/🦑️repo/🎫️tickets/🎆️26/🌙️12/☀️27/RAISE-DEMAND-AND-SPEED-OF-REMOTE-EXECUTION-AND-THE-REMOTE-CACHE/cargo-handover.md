# 🤝️ Cargo handover, steps A and B (stage, 27 December)

**Nothing is tested.** No test, type check or Cargo ran. Only the two Python vector writers and a JSON parse ran.

Stage: `~/.local/share/semio/cargo-handover-stage`, `after`: `b7-source-stage`.

R = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation`

## Files (all below R)

- Changed, base = live: `🧳️carried-source/` `🟦️.ts`, `📤️send/🟦️.ts`, `📥️receive/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/` (3 files).
- Changed, base = b7-source: `👷️worker/🟦️.ts` (10 diff lines).
- New: `🤝️handover/` `🟦️.ts`, `🧬️schema`, `🪪️identity`, `🔒️hold`, `🎛️coordinator`, `🔌️fleet`, `🧪️tests/` (3 files).
- Not changed: `🔌️client`, `🧬️schema` of remote-operation, the catalogue, Rust. `🚉️land` only in the second stage. So nothing of cargo-need-stage is touched.

## What it does

- A: links that stay inside the source are carried; others are refused by name. Each excluded folder has its reason in the schema. The result of a worker names source digest, compiler and lock digest; a difference is never a verdict.
- Compiler: named as the offload names it (the `semio-toolchain` value, `detectWorkerRustcV1`, which uses `parseRustcIdentityV1`), from the registered `rustc`, asked in the checkout root, with `RUSTUP_AUTO_INSTALL=0`. `rustcVersionTextV1` is not used: it takes no working folder, so the toolchain file would not decide. Unreadable: a worker refuses before it takes the source; the hub keeps the run (reason `compiler`). That this is the very compiler the Cargo ingress picks is read from code, not proven; the proof has to compare it.
- B: `--where=hub|fleet|auto`, default `hub`. New words: clippy, `--workspace`, `--features`, `--no-default-features`, `--all-features`, `--keep-going`, `--jobs`, several test filters. Anything else runs on the hub with the reason.
- The source is sent completely, while the overlay is held, before any worker is asked. The overlay is released at the commit to a worker (below).
- Commitment: one synchronous step from `open` to `hub` or to one worker. Hub: its first Cargo line. Worker: its first progress note of the source lane (lane held, before Cargo). The other side is aborted in the same step.
- Placement: 60 s before the hub starts, at most 20 s per worker. While the hub waits, workers are asked every 10 s. Asking during the hub queue is not counted in the 60 s.
- A verdict is exit 0 or 101 of Cargo, without signal or memory/disk signs. A missing file or a stale lock goes to the hub.
- Last line of each handed run: `[handover] {"version":1,"ran":…,"worker":…,"reason":…,"waitedSeconds":…,"exit":…}`.
- `cargo carried --action=check` no longer keeps going by itself: `--keep-going` is now a choice.

## The `--where` stage (for fast-landings)

`~/.local/share/semio/cargo-handover-where-stage`, `after`: `cargo-handover-stage`, `stage-pool-stage`. Base: stage-pool for 4 files, live for `⌨️command`. Kept apart, because stage-pool may land first. Untested.

The overlay rules:

1. The overlay is held while the source is sent and while the hub may run from it.
2. At the first commit to a worker `release()` is called once and not waited for. A failure is one line of `🎭️stage-run` and changes no verdict.
3. After it nothing reads the overlay. The release waits for reads under way (a second send, a hub process that is being stopped). A dropped pack is then "source no longer available".
4. After the release a lost worker is replaced once by the manifest digest alone. Every later hub run takes a new overlay, asks no worker any more, says that this is a new source and puts `sourceTakenAnew: true` into the record.
5. A run that stays on the hub behaves as before. With `--where=hub` none of the new code runs.

Point 4 also holds for the other ways back to the hub after a commit (refusal, missing file, lock file, mismatch).

Exact diff:

```diff
--- 🎭️stage-run/🟦️.ts
+++ 🎭️stage-run/🟦️.ts
@@ -171,3 +171,3 @@
  });
- let record:(()=>Promise<void>)|undefined,released:Promise<void>|undefined;
+ let record:(()=>Promise<void>)|undefined,released:Promise<void>|undefined,given=false;
  const release=():Promise<void>=>released??=(async()=>{try{await record?.();}finally{taken.release();}})();
@@ -242,4 +242,4 @@
   };
-  return await body(overlay,changeset,policy,release);
- }finally{await release();}
+  return await body(overlay,changeset,policy,()=>{given=true;return release();});
+ }finally{await release().catch(error=>{if(!given)throw error;notice(text("progress.pool.unrecorded",{overlay:taken.overlay,detail:String((error as Error)?.message??error).slice(0,200)}));});}
 }
--- 🎭️stage-run/🦀️cargo/🟦️.ts
+++ 🎭️stage-run/🦀️cargo/🟦️.ts
@@ -13,4 +13,4 @@
 export const STAGE_CARGO_PROTOCOL_V1=Object.freeze({...schema.definitions.Cargo.const});
-/** 🪆️ One Cargo ingress call in the overlay: the arguments after `--`, the store and configuration of `repo cargo`, the overlay folder it runs in, the environment, a cancellation signal and a receiver of the output lines as they come. */
-export type StageCargoRunV1=Readonly<{root:string;overlay:string;arguments:readonly string[];store:string;configuration:string;environment:NodeJS.ProcessEnv;requireLiveDoor?:boolean;signal?:AbortSignal;line?:(line:string)=>void}>;
+/** 🪆️ One Cargo ingress call in the overlay: the arguments after `--`, the store and configuration of `repo cargo`, the overlay folder it runs in, the environment, a cancellation signal and a receiver of the output lines as they come. A run in a pooled overlay may `release` it, after which the overlay must not be touched, and `anew` takes the stage again for one more call. */
+export type StageCargoRunV1=Readonly<{root:string;overlay:string;arguments:readonly string[];store:string;configuration:string;environment:NodeJS.ProcessEnv;requireLiveDoor?:boolean;signal?:AbortSignal;line?:(line:string)=>void;release?:()=>Promise<void>;anew?:(call:(run:StageCargoRunV1)=>Promise<StageCargoOutcomeV1>)=>Promise<StageCargoOutcomeV1>}>;
 /** 🏁️ How one Cargo ingress call ended: its exit status (`null` when a signal ended it), the signal and everything it wrote to standard output and error. */
@@ -150,3 +150,3 @@
  const environment=stageCargoEnvironmentV1(request);
- const run=async(overlay:string,live:boolean,args:readonly string[]):Promise<StageRunResultV1>=>{
+ const run=async(overlay:string,live:boolean,args:readonly string[],release?:()=>Promise<void>):Promise<StageRunResultV1>=>{
   const answer=(status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"cargo",stage:request.directory,overlay,status,seconds:Math.round((now()-begin)/100)/10,lines});
@@ -154,3 +154,4 @@
   try{
-   const outcome=await (ports.cargo??stageCargoIngressV1)({root:request.root,overlay,arguments:args,store,configuration,environment,line:notice,...live?{requireLiveDoor:true}:{},...request.signal?{signal:request.signal}:{}});
+   const on=(folder:string):StageCargoRunV1=>({root:request.root,overlay:folder,arguments:args,store,configuration,environment,line:notice,...live?{requireLiveDoor:true}:{},...request.signal?{signal:request.signal}:{}});
+   const outcome=await (ports.cargo??stageCargoIngressV1)({...on(overlay),...release?{release,anew:call=>withStageOverlayV1(request,ports,fresh=>call(on(fresh)))}:{}});
    const lines=outcome.status===0?outcome.output.split("\n").filter(Boolean).slice(-rule.tailLines):stageCargoFailureLinesV1(outcome,request.language);
@@ -160,3 +161,3 @@
  if(patched)return withPatchOverlayV1(request,ports,overlay=>rustDoorV1({root:request.root,overlay},environment).kind,(overlay,{live})=>run(overlay,live,patchCargoArgumentsV1(overlay,request.files)));
- return withStageOverlayV1(request,ports,overlay=>run(overlay,false,request.files));
+ return withStageOverlayV1(request,ports,(overlay,_changeset,_policy,release)=>run(overlay,false,request.files,release));
 }
--- 🎭️stage-run/📖️texts/🔣️.json
+++ 🎭️stage-run/📖️texts/🔣️.json
@@ -9,4 +9,4 @@
     "usage": {
-      "en": "Expected: repo stage quickcheck <stage> [--json] [--language en|de] | repo stage test <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage typecheck <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage lock <stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <cargo args>",
-      "de": "Erwartet: repo stage quickcheck <Stage> [--json] [--language en|de] | repo stage test <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage typecheck <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage lock <Stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <Stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <Cargo-Argumente>"
+      "en": "Expected: repo stage quickcheck <stage> [--json] [--language en|de] | repo stage test <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage typecheck <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage lock <stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <stage> [--where=hub|fleet|auto] [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <cargo args>",
+      "de": "Erwartet: repo stage quickcheck <Stage> [--json] [--language en|de] | repo stage test <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage typecheck <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage lock <Stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <Stage> [--where=hub|fleet|auto] [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <Cargo-Argumente>"
     },
@@ -339,2 +339,6 @@
       "de": "[stage] {paths} geschriebene(n) Pfad(e) vermerkt: {files} Datei(en) und {folders} Ordner in {seconds} s durchsucht"
+    },
+    "progress.pool.unrecorded": {
+      "en": "[stage] releasing the overlay {overlay} failed ({detail}); without a finished marker the next run sets it aside and builds a new one",
+      "de": "[stage] Die Freigabe des Overlays {overlay} ist gescheitert ({detail}); ohne Fertig-Markierung legt der nächste Lauf es beiseite und baut ein neues"
     },
--- 🎭️stage-run/⌨️command/🟦️.ts
+++ 🎭️stage-run/⌨️command/🟦️.ts
@@ -7,2 +7,4 @@
 import {stageCargoV1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
+import {handoverStageCargoV1} from "../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🤝️handover/🔌️fleet/🟦️.ts";
+import {handoverWhereV1} from "../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🤝️handover/🟦️.ts";
 import {stageQuickCheckV1} from "../⚡️quickcheck/🟦️.ts";
@@ -52,3 +54,4 @@
  try{
-  const options=stageArgumentsV1(args),shown=options.language??language;
+  const split=handoverWhereV1(args),options=stageArgumentsV1(split.args),shown=options.language??language;
+  const handover=split.where==="hub"?undefined:handoverStageCargoV1({where:split.where,language:shown,...ports.run?.cargo?{base:ports.run.cargo}:{}});
   process.once("SIGINT",abort);process.once("SIGTERM",abort);
@@ -57,6 +60,6 @@
    const request={root,directory:resolve(ports.directory??process.cwd(),options.stage),files:options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:controller.signal,resync:options.resync,...options.stale?{stale:options.stale}:{},...options.store===undefined?{}:{store:options.store},...options.configuration===undefined?{}:{configuration:options.configuration}};
-   result=await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV1>[0])=>stageQuickCheckV1(input)})[options.command](request,ports.run);
+   result=await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV1>[0])=>stageQuickCheckV1(input)})[options.command](request,handover?{...ports.run,cargo:handover.cargo}:ports.run);
   }finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
   write(options.json?JSON.stringify(result,null,2):renderStageResultV1(result,shown));
-  return result.status==="passed"?0:result.status==="failed"?1:result.status==="unverified"?3:130;
+  return result.status==="passed"?0:result.status==="failed"?handover?.exit()||1:result.status==="unverified"?3:130;
  }catch(error){
--- 🎭️stage-run/🧪️tests/🟦️.ts
+++ 🎭️stage-run/🧪️tests/🟦️.ts
@@ -3,3 +3,3 @@
 import {spawnSync} from "node:child_process";
-import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
+import {chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
 import {tmpdir} from "node:os";
@@ -11,2 +11,4 @@
 import {landHashV1,readLandPolicyV1} from "../../🟦️.ts";
+import {landOverlayMarkerV1} from "../../🪟️overlay/🟦️.ts";
+import {liveTree,ports,request as pooled,stageFolder} from "../🎰️pool/🧪️tests/🎬️scene.ts";
 import fixture from "./🔣️overlay-paths.json" with {type:"json"};
@@ -225 +227,19 @@
 }));
+
+test.skipIf(process.platform==="win32"||process.getuid?.()===0)("a release the body asked for and that fails keeps the result and says once that the overlay has no finished marker; the run's own release fails the run",scratch(async directory=>{
+ const live=liveTree(directory),stage=stageFolder(directory,"stage",live),base=join(directory,"base");
+ for(const [language,handed,expected] of [["en",true,"without a finished marker"],["de",true,"ohne Fertig-Markierung"],["en",false,""]] as const){
+  const lines:string[]=[];let overlay="";
+  const run=withStageOverlayV1({...pooled(live,stage,line=>lines.push(line)),language},ports(directory),async(folder,_changeset,_policy,release)=>{
+   overlay=folder;mkdirSync(join(folder,landOverlayMarkerV1+"."+process.pid),{recursive:true});chmodSync(base,0o555);
+   if(handed)await release().catch(()=>{});
+   return "result";
+  });
+  try{
+   if(handed)expect(await run).toBe("result");else await expect(run).rejects.toThrow();
+   expect(existsSync(join(overlay,landOverlayMarkerV1))).toBe(false);
+   expect(lines.filter(line=>expected!==""&&line.includes(expected)).length).toBe(handed?1:0);
+   if(!handed)expect(lines.some(line=>line.includes("without a finished marker"))).toBe(false);
+  }finally{chmodSync(base,0o755);}
+ }
+}));
```

A failed release that the body asked for is said once, by `🎭️stage-run` (`progress.pool.unrecorded`); the coordinator stays silent. The test is the last one of `🎭️stage-run/🧪️tests/🟦️.ts` (no vectors, as its neighbours; skipped on Windows and as root).

Seen in the code of stage-pool, not changed: `record()` catches its own errors and then writes no marker **without any line**, and `release()` succeeds. So the new line covers only a release that really throws. It can also throw after the marker was written (holder record); the text stays true then.

## Blocker g1-m14-677 (read from code, not reproduced)

- A carried source is always built from one path (`<cache>/f/w/0/t`). `repo cargo` picks a `warm` or `kin` lane by workspace path, crate set and flavour (`🧵️lane/🏊️pool`, `planPoolAcquireV1`), so lanes are shared between sources. Units of two sources can meet.
- `checksum-freshness` is on in `.cargo/config.toml`, so rustc sources should be judged by content. Why the macro crate still counted as fresh is not explained. Build scripts are judged by time.
- Closed in the stage: a carried run passes `--fresh-lane`. Units then come from the content-addressed unit cache only. Cost per run: not measured; **the proof has to measure it** (accepted by the coordinator).

## Exclusions

`.git`, `.cache`, `node_modules`, `target`, `.DS_Store` (as before), `.🧬semio` and `.nx` (links that leave a stage overlay). That no crate reads `.🧬semio` is **not proven** (checked: repo library includes and four manifests); a missing file is repeated on the hub. Large folders not excluded and not measured: map data and media in `✏️s` and `🧰️framework`. A stage overlay holds only manifests of `🎓️teaching`, `♻️mit-bestand`, `🏢️semio-tech`.

## Open

- A verdict needs a worker that runs this code; older workers refuse the new arguments.
- `-- -D warnings` of clippy, `--release`, `--message-format` and `build --target` stay on the hub.
- A `build` without `--target` is handed over; its outputs stay on the worker.
- The full log by digest is not fetched; the live stream is what the caller sees.
- A lost worker is not requeued (`requeueMilliseconds` 1); not covered by a test (needs a fake scheduler).
- Worker checkout paths with spaces are only partly rewritten.
- Windows workers need the right to create links, else they refuse.

## Commands

From the checkout root. The overlay of a stage holds only that stage, so first chain the stages:

```
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation"
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/land-chain-stage.py" ~/.local/share/semio/cargo-handover-test "cargo handover test chain" ~/.local/share/semio/empty-lower ~/.local/share/semio/5a8-1-stage ~/.local/share/semio/b7-source-stage ~/.local/share/semio/stage-pool-stage ~/.local/share/semio/cargo-handover-stage ~/.local/share/semio/cargo-handover-where-stage
repo stage test ~/.local/share/semio/cargo-handover-test --language=en -- "$R/🤝️handover/🧪️tests/🟦️.test.ts" "$R/🧳️carried-source/🧪️tests/🟦️.test.ts" "$R/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts"
repo stage typecheck ~/.local/share/semio/cargo-handover-test --language=en
```

## Red without the change

Run the same `repo stage test` on a chain whose last stage holds only the `🧪️tests` files of this stage.

| Test | Without the change |
| --- | --- |
| all of `🤝️handover/🧪️tests` | red: the modules do not exist |
| carried: "rows, packs and command lines equal the independent oracle" | red: no `--fresh-lane`, new words |
| carried: "links and exclusions resolve…", "a link that stays inside…", "a link that leaves…" | red |
| carried: "a worker names the source, compiler and lock file…" | red |
| compiler cases (hub and worker) | red |
| release once, no read after it, lost then other worker then new overlay, failed release, gone source | red (in `🤝️handover` and carried) |
| carried: "a file that changes while the source is uploaded is refused" | **green already**: kept as a guard |

`🧪️tests/🟦️.ts` of remote-operation is only a regression run.
