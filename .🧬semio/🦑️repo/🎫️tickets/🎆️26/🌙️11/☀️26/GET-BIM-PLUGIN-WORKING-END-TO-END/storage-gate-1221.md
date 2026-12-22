# Storage gate refused the bim retry (prototype-00-lean), 2026-12-21

## Verdict

The hypothesis is **confirmed in effect, corrected in mechanism**. A retry is charged the whole pass again although its lane already holds most of it. The gate (`admitPassStorageV1`) is not at fault: a credit for held outputs exists and is applied before the gate, but it has always been zero because the planner and the broker name units differently.

Paths below are relative to `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build`.

## Evidence

| Question | Answer | Where |
|---|---|---|
| Prediction | Whole pass: every unit of the closure, once per invocation. Nothing about the lane's content enters. Then replaced by the 0.9 quantile of the growth ledger when that is larger. | `🧩️component-pass/🟦️.ts` `componentBatchesV1` (lines 304-330), learned replacement at line 1495 |
| Where 3313 MiB came from | Exactly the 0.9 quantile of the last 16 ledger rows of `semio-hub-bim-component`: 3313.08 MiB. | `…/x/p-16c1dec9/m/components/storage-growth.jsonl`, `💾️storage-gate/🟦️.ts` `learnedBatchBytesV1` |
| Are held bytes credited? | By design yes (`netBatch`, `retainedBatchBytesV1`), but never here: no "outputs of earlier attempts" line in the log. | `🧩️component-pass/🟦️.ts` 1021-1024, 1116, 1500-1503 |
| Why the credit is zero | The broker records `…|prototype+lto-off+cgu-16|lib` (`unitKeyV1` with `codegenUnits`); `unitGraphHistoryKeyV1` builds the key without `codegenUnits` and, for build scripts, without `version`. | `🎟️admission/🟦️.ts` 158-161, `🧩️component-pass/🟦️.ts` 248-251 |
| Real data | 1130 distinct units of the three attempts: all 1130 have history under the broker key, 0 under the planner's key form. | `runs/{wGOaWfc,w9Eez5M,wb5dML5}/r/units.json`, `build-telemetry/units.jsonl` |
| Second effect of the same defect | The footprint was never measured: every unit fell to its kind's pool median (about 943 MiB for these units, 3406 MiB from their own rows), so only the ledger kept the prediction near reality. | replay of the above |
| Same lane on retry? | Yes. All three compiling attempts wrote into `u/l/p8ed9d9` (737, 4 and 392 units); the retries run inside one `withRepositoryComponentLaneV1` callback, which also keeps the retained ledger. | `🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` 314-346 |
| "no lane image" | Wrong root. The component lane lives in the store's unit cache (`…/x/p-16c1dec9/m/u`, inside a fixed funded image of 11775 MiB), but `growStorage` asks `growLaneImageV1(options.workspace, …)`, which looks in the workspace's home cache. It could not have grown either way; the message hid the fixed size and the way out. | `🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts` 60, `…/🏊️pool/📍️placement/🔌️real/🟦️.ts` 64-67 |

## Fix

1. `unitGraphHistoryKeyV1` passes the unit graph's `profile.codegen_units` and the package version to `unitKeyV1`. This revives the retained credit and the measured footprint together.
2. `growLaneImageV1` takes the unit cache root that holds the lane; the component lane passes `options.cacheRoot`.

The gate's arithmetic is unchanged: it still refuses when the uncredited rest plus the reserve does not fit (new cases "the lane holds nothing" and "only the small build script is still in the lane").

With the fix the fourth attempt would predict about 3406 MiB and needs a credit of at least 1367 MiB to pass at 4087 MiB free; the three earlier attempts compiled about 3.1 GiB into that lane (ledger rows 1293, 117 and 1709 MiB).

## Verification

Run without touching live sources (a Bun preload served the patched modules from the session scratchpad):

- New tests on the live tree: 3 of 3 fail. With the patch: 3 of 3 pass.
- `component batches follow…`, `unit-graph identities…`, storage-gate `🟦️.ts` and `warm-batch-credit.test.ts` with the patch: pass, except `actual provisional owner…` and `actual provisional wait…`, which fail the same way on the unpatched tree (not touched here).

## Apply

After the running build has finished, from the repository root (plain `patch`, no git command that writes):

```sh
awk '/^```diff$/{f=1;next} /^```$/{f=0} f' ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/storage-gate-1221.md" | patch -p1
```

Then run the two new tests and the storage-gate and component-pass tests through `repo`.

## Unproven / open

- The lane `p8ed9d9` no longer exists, so its 3.5 GiB and the credit its files would have earned were not measured.
- No native build and no typecheck ran with the patch.
- The measured footprint now takes effect for every pass; a pass the pool median used to underestimate may now be split into more batches or refused up front.
- The credit lives only for one invocation (`retainedUnits`). A new build that reuses a warm lane is still charged the whole pass; crediting across invocations would need a persisted witness and is a separate design.
- The compiler image stays a fixed child; only its refusal text becomes informative.

## After the patch: refusal of the retry, run `wwyH70h` (22:23)

The patch is applied and the credit was logged as 3059 MiB. The run was still refused: 4494 MiB needed (2446 predicted), 4286 free, 208 short.

**Verdict: 2446 MiB is not the footprint of a link-only remainder. Units that Cargo restored again inside this run were not credited.**

Replay with the production planner on the unit graph of the next run (`runs/wisi6xX/l`), history cut at the time of the refusal, sizes taken from history because lane `p0cce7e` is gone:

| Part of the pass | MiB |
|---|---|
| Whole closure (1204 charges) | 3824 |
| Credit against the 1094 units of the first attempt `wf5nfnN` | 3057 (log: 3059) |
| Of that credit, on 464 units that `wwyH70h` restored again | about 1690 |
| Prediction when exactly those 464 lose their credit | 2452 (report: 2446) |
| 42 units only in `wwyH70h` | 151 |
| 69 units recorded by neither run, including the final link (195) | 544 |

A correct second admission would have predicted at most about 617 MiB (2665 needed, 4286 free): admitted. If everything but the link was compiled, about 195 MiB.

**Mechanism.** `wwyH70h` shows 506 restored units, no finished pass and then the gate's refusal, so the pass was admitted a second time inside one driver run. The path that does that is the requeue after a failed fleet placement (`🧩️component-pass/🟦️.ts`: `outcome.placementFailed`, `FleetPlacementFailedErrorV1`, then `runPass` again). The retained ledger is merged only when the driver ends, so the second admission compares the rewritten files with the first attempt's size and time and credits none of them. The requeue itself is inferred: the driver log of this run is gone.

**Fix direction (not written as a patch).** Merge the finished units of `broker.units()` into the retained ledger immediately before every `netBatch` in `runPass`, by moving the recording block at the end of the driver into one function used in both places. Separately, units that are already fresh in a reused lane never reach the broker and stay uncredited.

## Patch

```diff
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️paths/🟦️.ts
@@ -10,4 +10,10 @@
  const [location,fragment=""]=identity.split("#");
  return decodeURIComponent(fragment.includes("@")?fragment.slice(0,fragment.lastIndexOf("@")):location!.split("/").at(-1)!);
+}
+
+/** 🔢️ Reads the version Cargo's package identity ends with. */
+export function cargoUnitPackageVersionV1(identity:string):string{
+ const fragment=identity.split("#")[1]??"";
+ return fragment.slice(fragment.lastIndexOf("@")+1);
 }
 
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/planner-broker-key.test.ts
@@ -0,0 +1,43 @@
+import { expect, test } from "bun:test";
+import { spawnSync } from "node:child_process";
+import { readFileSync } from "node:fs";
+import { resolve } from "node:path";
+import { pathToFileURL } from "node:url";
+import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
+import { unitKeyV1 } from "../../../🎟️admission/🟦️.ts";
+import { componentBatchesV1, unitGraphHistoryKeyV1 } from "../../🟦️.ts";
+import { retainedBatchBytesV1, storageGateV1, type RetainedAttemptV1 } from "../🟦️.ts";
+
+const MiB = 1024 ** 2;
+const text = readFileSync(new URL("./🧫️fixtures/planner-broker-key.json", import.meta.url), "utf8");
+const fixture = JSON.parse(text.replaceAll("path+file:///w", "path+" + pathToFileURL(resolve("/w")).href).replaceAll('"/w/', JSON.stringify(resolve("/w") + "/").slice(0, -1)));
+const keys: string[] = fixture.units.map((row: any) => unitKeyV1(row.request, fixture.profile));
+
+test("the planner names every compiled unit as the broker records it, and Python derives the same keys", () => {
+  expect(fixture.graph.units.map((unit: any) => unitGraphHistoryKeyV1(unit, fixture.profile))).toEqual(keys);
+  const oracle = spawnSync(testPythonV1() ?? "python3", ["-I", "-c", String.raw`import json,sys
+data=json.load(sys.stdin)
+def key(unit):
+    location,fragment=unit["pkg_id"].split("#")
+    name,_,version=fragment.rpartition("@")
+    name=name or location.rsplit("/",1)[-1]
+    crate=unit["target"]["name"].replace("-","_")
+    owner=name+"#"+version if crate=="build_script_build" else name
+    return "|".join([owner+"@"+crate,unit["platform"] or "host",data["profile"]+"+cgu-"+str(unit["profile"]["codegen_units"]),",".join(sorted(unit["target"]["crate_types"]))])
+print(json.dumps([key(unit) for unit in data["graph"]["units"]]))`], { input: JSON.stringify(fixture), encoding: "utf8" });
+  expect(oracle.status, oracle.stderr).toBe(0);
+  expect(JSON.parse(oracle.stdout)).toEqual(keys);
+});
+
+test("a retry is charged only for what its lane does not hold, and a pass that lacks room is still refused", () => {
+  const history = new Map(fixture.units.map((row: any, index: number) => [keys[index]!, [{ outputBytes: row.outputMiB * MiB }]]));
+  const [batch] = componentBatchesV1(fixture.pass, fixture.graph, history as never, 1024 ** 4, fixture.footprints, undefined, fixture.profile);
+  expect({ bytes: batch!.bytes, measured: batch!.measured }).toEqual({ bytes: 3313 * MiB, measured: true });
+  const context = { lane: "/lane", source: "snapshot", toolchain: "toolchain" };
+  const attempt: RetainedAttemptV1 = { ...context, units: fixture.units.map((row: any, index: number) => ({ key: keys[index]!, files: [{ path: row.request.crate, size: row.outputMiB * MiB, modifiedNs: "1" }] })) };
+  for (const row of fixture.cases) {
+    const net = retainedBatchBytesV1(batch!, context, attempt, (path) => row.present.includes(path) ? { size: fixture.units.find((unit: any) => unit.request.crate === path).outputMiB * MiB, modifiedNs: "1" } : undefined);
+    const gate = storageGateV1({ headroomBytes: fixture.headroomMiB * MiB, reserveBytes: fixture.reserveMiB * MiB, predictedBytes: net.bytes, running: [] });
+    expect({ neededMiB: gate.neededBytes / MiB, admitted: gate.admitted }, row.name).toEqual({ neededMiB: row.neededMiB, admitted: row.admitted });
+  }
+});
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/planner-broker-key.json
@@ -0,0 +1,177 @@
+{
+ "profile": "prototype+lto-off",
+ "pass": {
+  "id": "p",
+  "manifest": "/w/Cargo.toml",
+  "profile": "prototype",
+  "target": "wasm32-wasip2",
+  "packages": [
+   {
+    "name": "comp",
+    "manifest": "/w/comp/Cargo.toml"
+   }
+  ]
+ },
+ "graph": {
+  "version": 1,
+  "roots": [
+   0
+  ],
+  "units": [
+   {
+    "pkg_id": "path+file:///w/comp#comp@0.1.0",
+    "target": {
+     "name": "comp",
+     "kind": [
+      "cdylib"
+     ],
+     "crate_types": [
+      "cdylib"
+     ],
+     "src_path": "/w/comp.rs"
+    },
+    "platform": "wasm32-wasip2",
+    "mode": "build",
+    "features": [],
+    "profile": {
+     "codegen_units": 64
+    },
+    "dependencies": [
+     {
+      "index": 1
+     },
+     {
+      "index": 2
+     }
+    ]
+   },
+   {
+    "pkg_id": "path+file:///w/base#0.1.0",
+    "target": {
+     "name": "base",
+     "kind": [
+      "lib"
+     ],
+     "crate_types": [
+      "lib"
+     ],
+     "src_path": "/w/base.rs"
+    },
+    "platform": "wasm32-wasip2",
+    "mode": "build",
+    "features": [],
+    "profile": {
+     "codegen_units": 16
+    },
+    "dependencies": []
+   },
+   {
+    "pkg_id": "path+file:///w/base#0.1.0",
+    "target": {
+     "name": "build-script-build",
+     "kind": [
+      "custom-build"
+     ],
+     "crate_types": [
+      "bin"
+     ],
+     "src_path": "/w/build-script-build.rs"
+    },
+    "platform": null,
+    "mode": "build",
+    "features": [],
+    "profile": {
+     "codegen_units": 256
+    },
+    "dependencies": []
+   }
+  ]
+ },
+ "units": [
+  {
+   "request": {
+    "package": "comp",
+    "version": "0.1.0",
+    "crate": "comp",
+    "target": "wasm32-wasip2",
+    "crateTypes": [
+     "cdylib"
+    ],
+    "codegenUnits": 64
+   },
+   "outputMiB": 1500
+  },
+  {
+   "request": {
+    "package": "base",
+    "version": "0.1.0",
+    "crate": "base",
+    "target": "wasm32-wasip2",
+    "crateTypes": [
+     "lib"
+    ],
+    "codegenUnits": 16
+   },
+   "outputMiB": 1800
+  },
+  {
+   "request": {
+    "package": "base",
+    "version": "0.1.0",
+    "crate": "build_script_build",
+    "target": "host",
+    "crateTypes": [
+     "bin"
+    ],
+    "codegenUnits": 256
+   },
+   "outputMiB": 13
+  }
+ ],
+ "footprints": {
+  "quantile": 0.95,
+  "poolQuantile": 0.5,
+  "bounds": {
+   "library": 16777216,
+   "component": 2147483648,
+   "procMacro": 67108864,
+   "buildScript": 33554432
+  }
+ },
+ "reserveMiB": 2048,
+ "headroomMiB": 4087,
+ "cases": [
+  {
+   "name": "every finished unit is still in the lane",
+   "present": [
+    "comp",
+    "base",
+    "build_script_build"
+   ],
+   "neededMiB": 2048,
+   "admitted": true
+  },
+  {
+   "name": "only the large library is still in the lane",
+   "present": [
+    "base"
+   ],
+   "neededMiB": 3561,
+   "admitted": true
+  },
+  {
+   "name": "the lane holds nothing",
+   "present": [],
+   "neededMiB": 5361,
+   "admitted": false
+  },
+  {
+   "name": "only the small build script is still in the lane",
+   "present": [
+    "build_script_build"
+   ],
+   "neededMiB": 5348,
+   "admitted": false
+  }
+ ]
+}
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
@@ -23,5 +23,5 @@
 import {concurrentEditErrorOfV1,concurrentEditV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
 import {UnitKilledErrorV1,cargoSilentExitV1,createErrorCaptureV1,killedUnitsV1,nativeBuildCleanupFailureV1,unitExitSignalV1,type UnitKillV1} from "./🩺️failure-diagnosis/🟦️.ts";
-import {cargoUnitPackageNameV1,requireCargoCompilerOutputPathsV1} from "../📏️paths/🟦️.ts";
+import {cargoUnitPackageNameV1,cargoUnitPackageVersionV1,requireCargoCompilerOutputPathsV1} from "../📏️paths/🟦️.ts";
 import {createUnitWaitPublisherV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⏳️unit-waits/🟦️.ts";
 import {holdLaneOfBuildDirectoryV1} from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
@@ -231,5 +231,5 @@
 
 /** 🦀️ Cargo's unit graph (`--unit-graph`, version 1) as the driver reads it. */
-export type CargoUnitGraphV1 = Readonly<{ version: 1; units: readonly Readonly<{ pkg_id: string; target: Readonly<{ name: string; kind: readonly string[]; crate_types: readonly string[]; src_path: string }>; platform: string | null; mode: string; features: readonly string[]; dependencies: readonly Readonly<{ index: number }>[] }>[]; roots: readonly number[] }>;
+export type CargoUnitGraphV1 = Readonly<{ version: 1; units: readonly Readonly<{ pkg_id: string; target: Readonly<{ name: string; kind: readonly string[]; crate_types: readonly string[]; src_path: string }>; platform: string | null; mode: string; features: readonly string[]; profile: Readonly<{ codegen_units: number | null }>; dependencies: readonly Readonly<{ index: number }>[] }>[]; roots: readonly number[] }>;
 
 /** 🪪️ The identity of one unit-graph node, joinable with {@link announcedUnitIdentityV1}. */
@@ -248,5 +248,5 @@
 export function unitGraphHistoryKeyV1(unit: CargoUnitGraphV1["units"][number], profile: string): string | null {
   if (unit.mode === "run-custom-build") return null;
-  return unitKeyV1({ package: cargoUnitPackageNameV1(unit.pkg_id), crate: unit.target.name.replaceAll("-", "_"), target: unit.platform ?? "host", crateTypes: unit.target.crate_types }, profile);
+  return unitKeyV1({ package: cargoUnitPackageNameV1(unit.pkg_id), version: cargoUnitPackageVersionV1(unit.pkg_id), crate: unit.target.name.replaceAll("-", "_"), target: unit.platform ?? "host", crateTypes: unit.target.crate_types, codegenUnits: unit.profile.codegen_units ?? undefined }, profile);
 }
 
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🧫️fixtures/🔣️.json
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🧫️fixtures/🔣️.json
@@ -667,4 +667,5 @@
       "units": [
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/comp-a#comp-a@0.1.0",
           "target": {
@@ -685,4 +686,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/comp-b#comp-b@0.1.0",
           "target": {
@@ -708,4 +710,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/base#base@0.1.0",
           "target": {
@@ -728,4 +731,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "registry+https://github.com/rust-lang/crates.io-index#extra@1.0.0",
           "target": {
@@ -742,4 +746,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/base#base@0.1.0",
           "target": {
@@ -1016,4 +1021,5 @@
       "units": [
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/comp-a#comp-a@0.1.0",
           "target": {
@@ -1037,4 +1043,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/comp-b#comp-b@0.1.0",
           "target": {
@@ -1063,4 +1070,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/base#base@0.1.0",
           "target": {
@@ -1086,4 +1094,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "registry+https://github.com/rust-lang/crates.io-index#extra@1.0.0",
           "target": {
@@ -1103,4 +1112,5 @@
         },
         {
+          "profile": { "codegen_units": null },
           "pkg_id": "path+file:///w/base#base@0.1.0",
           "target": {
--- a/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts
@@ -60,9 +60,9 @@
 }
 
-/** 📈️ Stretches the shard image of lane `lane` of `workspace` so the lane has `minimumFreeBytes` free (see `ensureLaneImageV1`, which grows an existing image the plan admits against the host keep and the commitment budget while no other process holds it): whether the image grew and, when it did not, the reason the lifecycle gave (`busy`, `at-cap`, `host-short`, ...). Never raises except for a cancellation.
+/** 📈️ Stretches the shard image of lane `lane` of the unit cache `root` that holds it so the lane has `minimumFreeBytes` free (see `ensureLaneImageV1`, which grows an existing image the plan admits against the host keep and the commitment budget while no other process holds it): whether the image grew and, when it did not, the reason the lifecycle gave (`busy`, `at-cap`, `host-short`, ...). Never raises except for a cancellation.
  * @see ../../🧩️image/🟦️.ts */
-export async function growLaneImageV1(workspace:string,lane:string,minimumFreeBytes:number|undefined,signal?:AbortSignal):Promise<Readonly<{grown:boolean;detail:string}>>{
+export async function growLaneImageV1(root:string,lane:string,minimumFreeBytes:number|undefined,signal?:AbortSignal):Promise<Readonly<{grown:boolean;detail:string}>>{
  try{
-  const root=join(homeDirectoryV1(workspace),"m","u"),ports=await laneImagePortsV1(root,signal);
+  const ports=await laneImagePortsV1(root,signal);
   if(ports===undefined)return{grown:false,detail:noLaneImageDetailV1(root)};
   const made=await ensureLaneImageV1(root,lane,ports,undefined,minimumFreeBytes);
@@ -73,4 +73,4 @@
 /** 📏️ Grows the idle shard image of lane `lane` to a right size for `projectedBytes` of new growth before its command waits for room that cannot appear in a shard too small for it: the image is stretched (a fresh larger copy, see `ensureLaneImageV1`) while nothing holds it, so the command starts at once. Returns whether the image grew; false for a held, off or unchanged image. Never raises except for a cancellation. */
 export async function growIdleShardForProjectionV1(workspace:string,lane:string,projectedBytes:number,signal?:AbortSignal):Promise<boolean>{
- return(await growLaneImageV1(workspace,lane,laneProjectedMinimumBytesV1({projectedBytes}),signal)).grown;
+ return(await growLaneImageV1(join(homeDirectoryV1(workspace),"m","u"),lane,laneProjectedMinimumBytesV1({projectedBytes}),signal)).grown;
 }
--- /dev/null
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🧪️tests/fixed-compiler-image-growth.test.ts
@@ -0,0 +1,17 @@
+import { expect, test } from "bun:test";
+import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
+import { tmpdir } from "node:os";
+import { join } from "node:path";
+import { growLaneImageV1 } from "../🟦️.ts";
+
+test("a lane refused growth inside a fixed compiler image names that image and its size", async () => {
+  const image = mkdtempSync(join(tmpdir(), "fixed-image-"));
+  try {
+    const cache = join(image, "m", "u");
+    mkdirSync(cache, { recursive: true });
+    writeFileSync(join(image, "image.json"), JSON.stringify({ filesystemBytes: 11775 * 1024 ** 2 }));
+    const made = await growLaneImageV1(cache, "p1", 1);
+    expect(made.grown).toBe(false);
+    expect(made.detail).toContain("fixed funded child of 11775 MiB");
+  } finally { rmSync(image, { recursive: true, force: true }); }
+});
--- a/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts
@@ -58,5 +58,5 @@
      return commandWriteBytesV1(laneGrowth,usedBefore,usedAfter,uncontended,Date.now()-startedMs);
     };
-   const result=await body(Object.freeze({target:lane.paths.target,build:lane.paths.build,lane:Object.freeze({id:lane.paths.id,root:lane.paths.base}),cold:lane.choice!=="warm",recoverStorage:(minimumFreeBytes:number)=>lane.recoverStorage(minimumFreeBytes),growStorage:async request=>{const free=()=>{try{const row=nativeStatfsSyncV1(lane.paths.base);return Number(row.bavail)*row.bsize;}catch{return 0;}},before=free(),made=await growLaneImageV1(options.workspace,lane.paths.id,before+request.needBytes,options.control.signal);return Object.freeze({grownBytes:made.grown?Math.max(0,free()-before):0,detail:made.detail});}}));completed=true;return result;
+   const result=await body(Object.freeze({target:lane.paths.target,build:lane.paths.build,lane:Object.freeze({id:lane.paths.id,root:lane.paths.base}),cold:lane.choice!=="warm",recoverStorage:(minimumFreeBytes:number)=>lane.recoverStorage(minimumFreeBytes),growStorage:async request=>{const free=()=>{try{const row=nativeStatfsSyncV1(lane.paths.base);return Number(row.bavail)*row.bsize;}catch{return 0;}},before=free(),made=await growLaneImageV1(options.cacheRoot,lane.paths.id,before+request.needBytes,options.control.signal);return Object.freeze({grownBytes:made.grown?Math.max(0,free()-before):0,detail:made.detail});}}));completed=true;return result;
   }finally{if(!completed)holdLaneV1(options.cacheRoot,lane.paths.id,Date.now());const failedGrowth=!completed&&grown?await grown():0;await headroom.release(completed?grown:failedGrowth>headroom.reservedBytes?()=>failedGrowth:undefined,lane.choice==="warm"?"warm":"cold");}
   });
```
