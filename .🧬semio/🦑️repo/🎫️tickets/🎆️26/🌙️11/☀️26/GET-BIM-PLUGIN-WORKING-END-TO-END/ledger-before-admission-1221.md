# Every admission credits what the run has already built

## Trigger of the second admission (confirmed in the code)

- `🧩️component-pass/🟦️.ts`: a fleet pass whose final finds no worker sets `placementFailed` (broker, `🎟️admission` `placementFailures`), returns early (`if(outcome.placementFailed)return;`) and throws `FleetPlacementFailedErrorV1`.
- `🧵️job-slots/🟦️.ts`: that error drops the pass state, requeues the pass and reports `requeued` (the logged line). The next attempt calls `runPass`, and with it `admitPassStorageV1`, again.
- The retained ledger was written only in the driver's `finally`, so the second admission credited nothing the first attempt had restored or compiled.

## Change

- `retainRunUnitsV1` (storage gate): the newest record of each output decides; a successful one is witnessed with the files present now; repeating it changes nothing.
- `runPass` calls it before `netBatch`; the end of the driver calls the same function, so a cancellation between passes leaves the same ledger.
- Safety: `retainedCreditBytesV1` still checks size and modification time of every file at admission. A newer failed record earns no new witness. When a pass saw source drift, its units are superseded: they are not recorded and the earlier witness of their keys is dropped.
- `passWritten` of the readmitted pass is reset after measuring. Its earlier bytes are now credited, so counting them again as written would make the gate too lenient for passes admitted beside it.
- Also fixed: a unit restored twice in one run gave two records under one key, which the credit rule treats as ambiguous and credits with nothing. This also affected the end-of-driver merge.

## Test

`💾️storage-gate/🧪️tests/ledger-before-admission.test.ts` with `🧫️fixtures/ledger-before-admission.json` (schema `RetainedRunFixture`, SQLite as the independent model). 464 restored units, a real requeue through `runPassesInJobSlotsV1`, 4286 MiB free, 2048 MiB reserve.

| Case | Needed MiB | Result |
|---|---|---|
| ledger merged only at driver end (old) | about 4507 | refused |
| requeued pass | 2667 | admitted |
| third admission after a second restore | 2667 | admitted |
| restored files gone, newer failed record, or superseded | 4356 | refused |

Unit sizes are chosen to match the run's totals; they are not the run's real sizes.

## Verification (patched modules served from scratch space, one test file per process)

- New test: passes with the patch; on the live tree it fails on the missing export. It also fails if the helper does nothing, and if the per-output deduplication is removed.
- 54 test files under `💾️storage-gate`, `🧵️job-slots` and `🧩️component-pass/🧪️tests`, live and patched: identical pass and fail counts in every file. Failures that exist on both sides are mostly laws that need the repo test harness; `♻️admission-retry` hit the 90 s limit on both.
- TypeScript checker on the two changed sources and the new test: no new diagnostics (2 on both sides).
- Not run: a native build or playground, repo test targets, the Rust side.
- Not covered by a test: the three call sites in the driver (`runPass`, drift marking, end of driver), which need a real Cargo pass.

## Still not credited

Units that are already fresh in the lane and were built by another invocation never reach the broker.

## Apply

```
awk '/^```diff$/{f=1;next} /^```$/{f=0} f' ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/ledger-before-admission-1221.md" | patch -p1
```

Run from the repository root. Independent of `lease-gate-patience-1221.md` (no shared file).

## Patch

```diff
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
@@ -71,7 +71,7 @@
 import { ADMISSION_POLICY_V1, NATIVE_BUILD_UNIT_CACHE_LANE_V1, decideGrantGrowthV1, admissionMemoryBytesV1, appendUnitHistoryV1, unitOutputNamesV1, admissionMemoryShareV1, admissionReserveBytesV1, buildSchedulerV1,schedulerCargoSelectionV1, compilerWrapperEnvironmentV1, capacityFloorMegabytesV1, parentCompilerGrantExactV1, parentCompilerMemoryAllowanceBytesV1, quantileR7V1, readUnitHistoryV1, recordUnitHistoryV1, startAdmissionBrokerV1, requireAdmissionProtocolAtManifestV1, unitHistoryPathV1, unitHistoryProfileV1, unitKeyV1, unitObservationV1, unitCeilingAlarmV1, unitObservationsV1, unitOutputBytesV1, type UnitObservationV1, type UnitRecordV1 } from "../🎟️admission/🟦️.ts";
 import { grantGrowthPortV1 } from "../🎟️admission/🌱️growth-port/🟦️.ts";
 import { cargoArtifactProfileLtoV1 } from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
-import { admitPassStorageV1, nativeBuildStorageFloorV1, NativeBuildReserveShortfallV1, laneStorageShortfallDeviceV1, runtimeLaneShortfallDeviceV1, scopedMountHeadroomV1, measureWriteMountsV1, batchAdditionsV1, learnedBatchBytesV1, readStorageGrowthV1, recordStorageGrowthV1, storageGrowthKeyV1, type StorageGrowPortV1, type RetainedChargeV1, type RetainedLedgerV1, retainedBatchBytesV1, retainedMatchV1, retainedUnitOfV1, mergeRetainedAttemptV1, observeRetainedFileV1 } from "./💾️storage-gate/🟦️.ts";
+import { admitPassStorageV1, nativeBuildStorageFloorV1, NativeBuildReserveShortfallV1, laneStorageShortfallDeviceV1, runtimeLaneShortfallDeviceV1, scopedMountHeadroomV1, measureWriteMountsV1, batchAdditionsV1, learnedBatchBytesV1, readStorageGrowthV1, recordStorageGrowthV1, storageGrowthKeyV1, type StorageGrowPortV1, type RetainedChargeV1, type RetainedLedgerV1, retainedBatchBytesV1, retainedMatchV1, retainRunUnitsV1, observeRetainedFileV1 } from "./💾️storage-gate/🟦️.ts";
 import { declareHostCapacityNeedV1 } from "../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
 import { CargoAttemptScopeV1, componentFleetChargeV1, componentFleetRemoteV1, serialFinalUnitGrowthV1, componentJobsLimitV1, componentPassPeakMegabytesV1, describeFleetComponentJobsV1, describeLocalComponentJobsV1, FleetPlacementFailedErrorV1, nativeBuildPassOffloadableV1, ParentComponentMemoryV1, planComponentJobSlotsV1, planLocalComponentJobsV1, runPassesInJobSlotsV1, type ComponentJobsDecisionV1, type FleetJobEventV1, type LocalJobSampleV1, type PassJobSlotV1 } from "./🧵️job-slots/🟦️.ts";
 import { cargoJobsV1, createJobserverV1, defaultJobserverStyleV1, localCargoJobserverTokensV1, withoutJobserverEnvironmentV1, type JobSlotV1 } from "../🎰️jobserver/🟦️.ts";
@@ -1022,6 +1022,8 @@
     const retained = options.retained, retainedContext = retainedWitness;
     return retained === undefined || retainedContext === undefined ? row : { ...row, bytes: retainedBatchBytesV1(row, retainedContext, retained.ledger.attempt, observeRetainedFileV1).bytes };
   };
+  const supersededUnits = new Set<object>();
+  const retainRunUnits = (): void => { if (options.retained !== undefined && retainedWitness !== undefined) retainRunUnitsV1(options.retained.ledger, retainedWitness, broker.units(), supersededUnits); };
   const componentKey = (pass: Pick<NativeBuildPassV1, "id">, name: string): string => `${batches.find((row) => row.pass.id === pass.id)?.parent ?? pass.id}/${name}`;
   const measureOutputs = (pass?: string): void => {
     const listed = new Map<string, readonly string[]>();
@@ -1113,7 +1115,11 @@
     const settled = new Promise<void>((accept) => { release = accept; });
     try {
       checkPassStart();
-      const predicted = netBatch(planned);
+      retainRunUnits();
+      try { measureOutputs(); } catch { void 0; }
+      passWritten.delete(pass.id);
+      const predicted = netBatch(planned), carried = batches.find((row) => row.pass.id === pass.id)!.bytes - predicted.bytes;
+      if (carried > 0) log(`[native-build] ${pass.id}: ${(carried / 1024 ** 2).toFixed(0)} MiB more are outputs this run has finished or restored, so they are not charged again / ${(carried / 1024 ** 2).toFixed(0)} MiB weitere sind Ausgaben, die dieser Lauf fertiggestellt oder wiederhergestellt hat, und werden nicht erneut berechnet`);
       await admitPassStorageV1({ pass: pass.id, predictedBytes: predicted.bytes, measured: predicted.measured, reserveBytes, headroom: headroomBytes, running: () => runningRows(), settled: () => [...[...inflight.values()].map((row) => row.settled), ...pendingReclaims], laneShortfall, limit: writeLimit, reconcile: () => { checkPassStart(); passAvailability.reconcile(); checkPassStart(); }, retire: () => retireStaleRunsV1(join(options.cacheRoot, policy.warmRoot), [basename(generation.root)], Date.now(), signal), hold: () => { inflight.set(pass.id, { bytes: predicted.bytes, settled }); }, ...(options.reclaimStorage ? { reclaim: options.reclaimStorage } : {}), ...(options.growStorage ? { grow: options.growStorage } : {}), check: checkPassStart, log, now: Date.now, sleep: (milliseconds) => new Promise<void>((accept) => setTimeout(accept, milliseconds)) });
       checkPassStart();
       startedPasses++;
@@ -1379,6 +1385,7 @@
         unitGraphs.set(pass.id,Promise.resolve(receiptGraph));
         log(`[native-build] ${pass.id}: recompiling in the held lane because compiler evidence disagrees on ${drift.path}`);
       }).finally(releaseScope);
+      if(outcome.earlyDrift??outcome.mixedSources??outcome.missingWitnessDrift)for(const unit of broker.units())if(unit.pass===pass.id)supersededUnits.add(unit);
       if(outcome.placementFailed)return;
       passWardenCancel=outcome.wardenCancel??undefined;
       const {exit,startMs,units,buildScripts,linked,passFiles,stderrTail,errors,tempfail}=outcome;
@@ -1620,15 +1627,7 @@
     ] });
     await historyWrites;
     if (units.length && !signal.aborted && (options.control.remainingMilliseconds() ?? Infinity) > 0) { measureOutputs(); await recordUnitHistoryV1(historyPath, unitObservationsV1(units, critical.remainingMs, outputBytes), historyOptions); }
-    if (options.retained !== undefined && retainedWitness !== undefined && units.length) {
-      const listed = new Map<string, readonly string[]>(), finished = units.filter((unit) => unit.exit === 0).flatMap((unit) => {
-        const directory = dirname(unit.artifact);
-        if (!listed.has(directory)) { try { listed.set(directory, readdirSync(directory)); } catch { listed.set(directory, []); } }
-        const row = retainedUnitOfV1(unit.key, directory, unitOutputNamesV1(unit.artifact, listed.get(directory)!));
-        return row === undefined ? [] : [row];
-      });
-      options.retained.ledger.attempt = mergeRetainedAttemptV1(options.retained.ledger.attempt, Object.freeze({ ...retainedWitness, units: Object.freeze(finished) }));
-    }
+    retainRunUnits();
     unitKills=killedUnitsV1(units.filter(unexpectedKill));
     for (const kill of unitKills) failureLines.push(kill.text);
     for (const unit of units) if (unit.exit !== 0 && !unitExitSignalV1(unit.exit)) failureLines.push(`[${unit.pass}] unit ${unit.package}@${unit.crate} (${unit.crateTypes.join(",")}) exited with ${unit.exit}`);
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts
@@ -1,6 +1,7 @@
 import { appendFileSync, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, statSync } from "node:fs";
 import { dirname, join } from "node:path";
 import { quantileR7V1 } from "../../🎟️admission/📐️quantile/🟦️.ts";
+import { unitOutputNamesV1 } from "../../🎟️admission/🟦️.ts";
 import schema from "./🧬️schema/🔣️.json" with { type: "json" };
 import { runContainedComponentPassV1 } from "../../🧯️warden-retry/🟦️.ts";
 import { retryArtifactCompilerTempfailV1 } from "../../🎟️admission/🔁️tempfail/🟦️.ts";
@@ -336,6 +337,24 @@
   return names.length === 0 || files.some((row) => row === undefined) ? undefined : Object.freeze({ key, files: Object.freeze(files as RetainedFileV1[]) });
 }
 
+/** 🧾️ Brings the witness up to what this driver run has finished or restored so far, before the next admission reads it: the newest record of each output decides, a successful one counts with the files present now, a superseded one (the next compile must rebuild it) also ends the earlier witness of its key, and repeating it changes nothing.
+ * @see ./🧪️tests/ledger-before-admission.test.ts */
+export function retainRunUnitsV1(ledger: RetainedLedgerV1, context: RetainedContextV1, records: readonly Readonly<{ key: string; artifact: string; exit: number }>[], superseded: ReadonlySet<object>, list: (directory: string) => readonly string[] = (directory) => { try { return readdirSync(directory); } catch { return []; } }, observe: (path: string) => RetainedObservationV1 = observeRetainedFileV1): void {
+  if (records.length === 0) return;
+  const listed = new Map<string, readonly string[]>(), rebuilt = new Set<string>(), finished: RetainedUnitV1[] = [];
+  for (const record of new Map(records.map((row) => [row.artifact, row])).values()) {
+    if (superseded.has(record)) rebuilt.add(record.key);
+    else if (record.exit === 0) {
+      const directory = dirname(record.artifact);
+      if (!listed.has(directory)) listed.set(directory, list(directory));
+      const unit = retainedUnitOfV1(record.key, directory, unitOutputNamesV1(record.artifact, listed.get(directory)!), observe);
+      if (unit !== undefined) finished.push(unit);
+    }
+  }
+  const prior = ledger.attempt && { ...ledger.attempt, units: ledger.attempt.units.filter((unit) => !rebuilt.has(unit.key)) };
+  ledger.attempt = mergeRetainedAttemptV1(prior, Object.freeze({ ...context, units: Object.freeze(finished) }));
+}
+
 /** 💳️ Credits present bytes once per lane in the order batches consume them.
  * @see ./🧪️tests/🐍️oracle/🐍️.py */
 export function creditPresentBytesV1<T extends Readonly<{bytes:number}>>(rows:readonly T[],lane:(row:T)=>string,present:(lane:string)=>number):readonly (T & Readonly<{credit:number}>)[]{
--- a/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json
@@ -396,6 +396,39 @@
         }
       }
     },
+    "RetainedRunFixture": {
+      "type": "object",
+      "additionalProperties": false,
+      "required": ["headroomMiB", "reserveMiB", "context", "groups", "cases"],
+      "properties": {
+        "headroomMiB": { "type": "integer", "minimum": 0 },
+        "reserveMiB": { "type": "integer", "minimum": 0 },
+        "context": {
+          "type": "object",
+          "additionalProperties": false,
+          "required": ["lane", "source", "toolchain"],
+          "properties": { "lane": { "type": "string", "minLength": 1 }, "source": { "type": "string", "minLength": 1 }, "toolchain": { "type": "string", "minLength": 1 } }
+        },
+        "groups": {
+          "type": "array",
+          "items": {
+            "type": "object",
+            "additionalProperties": false,
+            "required": ["name", "units", "unitKiB", "earlier", "run"],
+            "properties": { "name": { "type": "string", "minLength": 1 }, "units": { "type": "integer", "minimum": 1 }, "unitKiB": { "type": "integer", "minimum": 1 }, "earlier": { "type": "boolean" }, "run": { "enum": ["none", "restored", "compiled"] } }
+          }
+        },
+        "cases": {
+          "type": "array",
+          "items": {
+            "type": "object",
+            "additionalProperties": false,
+            "required": ["name", "fate", "neededMiB", "admitted"],
+            "properties": { "name": { "type": "string", "minLength": 1 }, "fate": { "enum": ["kept", "removed", "failed", "superseded", "restored-twice"] }, "neededMiB": { "type": "integer", "minimum": 0 }, "admitted": { "type": "boolean" } }
+          }
+        }
+      }
+    },
     "RetainedMergeCase": {
       "type": "object",
       "additionalProperties": false,
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/ledger-before-admission.json
@@ -0,0 +1,71 @@
+{
+ "headroomMiB": 4286,
+ "reserveMiB": 2048,
+ "context": {
+  "lane": "/lane",
+  "source": "snapshot",
+  "toolchain": "toolchain"
+ },
+ "groups": [
+  {
+   "name": "untouched",
+   "units": 630,
+   "unitKiB": 2220,
+   "earlier": true,
+   "run": "none"
+  },
+  {
+   "name": "restored",
+   "units": 464,
+   "unitKiB": 3728,
+   "earlier": true,
+   "run": "restored"
+  },
+  {
+   "name": "compiled",
+   "units": 42,
+   "unitKiB": 3680,
+   "earlier": false,
+   "run": "compiled"
+  },
+  {
+   "name": "pending",
+   "units": 69,
+   "unitKiB": 9172,
+   "earlier": false,
+   "run": "none"
+  }
+ ],
+ "cases": [
+  {
+   "name": "the requeued pass is charged only for what was never built",
+   "fate": "kept",
+   "neededMiB": 2667,
+   "admitted": true
+  },
+  {
+   "name": "a third admission after the same units were restored again",
+   "fate": "restored-twice",
+   "neededMiB": 2667,
+   "admitted": true
+  },
+  {
+   "name": "restored files that left the lane are charged and the pass is refused",
+   "fate": "removed",
+   "neededMiB": 4356,
+   "admitted": false
+  },
+  {
+   "name": "a newer failed compile of a restored unit is charged",
+   "fate": "failed",
+   "neededMiB": 4356,
+   "admitted": false
+  },
+  {
+   "name": "units the next compile must rebuild are charged although their files are unchanged",
+   "fate": "superseded",
+   "neededMiB": 4356,
+   "admitted": false
+  }
+ ]
+}
--- /dev/null
+++ b/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/ledger-before-admission.test.ts
@@ -0,0 +1,99 @@
+import { expect, test } from "bun:test";
+import Ajv from "ajv";
+import { Database } from "bun:sqlite";
+import { readFileSync } from "node:fs";
+import { dirname, join } from "node:path";
+import { FleetPlacementFailedErrorV1, runPassesInJobSlotsV1 } from "../../🧵️job-slots/🟦️.ts";
+import schema from "../🧬️schema/🔣️.json" with { type: "json" };
+import { retainedBatchBytesV1, retainRunUnitsV1, storageGateV1, type RetainedLedgerV1 } from "../🟦️.ts";
+
+const MiB = 1024 ** 2;
+type Group = Readonly<{ name: string; units: number; unitKiB: number; earlier: boolean; run: "none" | "restored" | "compiled" }>;
+type Case = Readonly<{ name: string; fate: "kept" | "removed" | "failed" | "superseded" | "restored-twice"; neededMiB: number; admitted: boolean }>;
+const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/ledger-before-admission.json", import.meta.url), "utf8")) as { headroomMiB: number; reserveMiB: number; context: { lane: string; source: string; toolchain: string }; groups: Group[]; cases: Case[] };
+const lane = fixture.context.lane;
+const units = fixture.groups.flatMap((group) => Array.from({ length: group.units }, (_, index) => ({ group, key: `${group.name}-${index}`, artifact: join(lane, `${group.name}-${index}`), path: join(lane, `${group.name}-${index}.rlib`), bytes: group.unitKiB * 1024 })));
+const batch = { bytes: units.reduce((sum, unit) => sum + unit.bytes, 0), charges: units.map((unit) => ({ key: unit.key, bytes: unit.bytes })) };
+
+/** 🧮️ The same requirement as SQLite derives it: the newest record of each output decides, a superseded key loses its earlier witness. */
+function sqlite(row: Case): number {
+  const db = new Database(":memory:");
+  try {
+    db.run("CREATE TABLE unit(key TEXT PRIMARY KEY, bytes INTEGER, earlier INTEGER, disk INTEGER); CREATE TABLE record(seq INTEGER PRIMARY KEY, key TEXT, exit INTEGER, superseded INTEGER)");
+    db.transaction(() => {
+      for (const unit of units) {
+        const built = unit.group.run !== "none", restored = unit.group.run === "restored";
+        db.run("INSERT INTO unit VALUES (?,?,?,?)", [unit.key, unit.bytes, unit.group.earlier ? 1 : null, row.fate === "removed" && restored ? null : built ? 2 : unit.group.earlier ? 1 : null]);
+        if (built) db.run("INSERT INTO record(key,exit,superseded) VALUES (?,0,?)", [unit.key, row.fate === "superseded" && restored ? 1 : 0]);
+        if (restored && row.fate === "failed") db.run("INSERT INTO record(key,exit,superseded) VALUES (?,1,0)", [unit.key]);
+        if (restored && row.fate === "restored-twice") db.run("INSERT INTO record(key,exit,superseded) VALUES (?,0,0)", [unit.key]);
+      }
+    })();
+    const { credit } = db.query(`
+      WITH newest AS (SELECT * FROM record WHERE seq IN (SELECT MAX(seq) FROM record GROUP BY key))
+      SELECT COALESCE(SUM(u.bytes), 0) AS credit FROM unit u LEFT JOIN newest n ON n.key = u.key
+      WHERE COALESCE(n.superseded, 0) = 0 AND u.disk = CASE WHEN n.exit = 0 THEN u.disk ELSE u.earlier END`).get() as { credit: number };
+    return Math.ceil((batch.bytes - credit) / MiB) + fixture.reserveMiB;
+  } finally { db.close(); }
+}
+
+/** 🎭️ Plays one run: an earlier attempt left its witness, the pass restores and compiles on a fleet slot, its final cannot be placed, and the job slots admit it again on the local one. */
+async function play(row: Case, retain: boolean): Promise<Readonly<{ neededMiB: number; admitted: boolean }>> {
+  const disk = new Map(units.filter((unit) => unit.group.earlier).map((unit) => [unit.path, "1"]));
+  const sizes = new Map(units.map((unit) => [unit.path, unit.bytes]));
+  const observe = (path: string) => disk.has(path) ? { size: sizes.get(path)!, modifiedNs: disk.get(path)! } : undefined;
+  const list = (directory: string) => [...disk.keys()].filter((path) => dirname(path) === directory).map((path) => path.slice(directory.length + 1));
+  const ledger: RetainedLedgerV1 = { attempt: { ...fixture.context, units: units.filter((unit) => unit.group.earlier).map((unit) => ({ key: unit.key, files: [{ path: unit.path, size: unit.bytes, modifiedNs: "1" }] })) } };
+  const records: { key: string; artifact: string; exit: number }[] = [], superseded = new Set<object>();
+  const admit = () => {
+    if (retain) retainRunUnitsV1(ledger, fixture.context, records, superseded, list, observe);
+    const net = retainedBatchBytesV1(batch, fixture.context, ledger.attempt, observe);
+    const gate = storageGateV1({ headroomBytes: fixture.headroomMiB * MiB, reserveBytes: fixture.reserveMiB * MiB, predictedBytes: net.bytes, running: [] });
+    return { neededMiB: Math.ceil(gate.neededBytes / MiB), admitted: gate.admitted };
+  };
+  const build = () => {
+    for (const unit of units.filter((one) => one.group.run !== "none")) {
+      disk.set(unit.path, "2");
+      records.push({ key: unit.key, artifact: unit.artifact, exit: 0 });
+    }
+  };
+  let release = (): void => undefined, first: ReturnType<typeof admit> | undefined, second: ReturnType<typeof admit> | undefined;
+  const held = new Promise<void>((accept) => { release = accept; });
+  await runPassesInJobSlotsV1([{ id: "holder", target: "wasm32-wasip2" }, { id: "final", target: "wasm32-wasip2" }], {
+    jobs: 3, check: () => undefined,
+    local: { maximum: 1, floorMegabytes: 0, peak: () => 1, sample: async () => ({ availableMegabytes: 100_000, ownedMegabytes: 0, pressure: "normal" }), pollMilliseconds: 1, progressMilliseconds: 0 },
+    fleet: { maximum: 1, slots: async () => 1, footprintMegabytes: 1, floorMegabytes: 0, sample: async () => ({ availableMegabytes: 100_000, ownedMegabytes: 0, pressure: "normal" }), pollMilliseconds: 1, progressMilliseconds: 0 },
+    run: async (pass, slot) => {
+      if (pass.id === "holder") return held;
+      if (slot === "fleet") {
+        first = admit();
+        build();
+        release();
+        throw new FleetPlacementFailedErrorV1("final: no worker took it");
+      }
+      if (row.fate === "restored-twice") { admit(); build(); }
+      for (const unit of units) {
+        if (unit.group.run !== "restored") continue;
+        if (row.fate === "removed") disk.delete(unit.path);
+        if (row.fate === "failed") { disk.set(unit.path, "3"); records.push({ key: unit.key, artifact: unit.artifact, exit: 1 }); }
+        if (row.fate === "superseded") superseded.add(records.find((record) => record.key === unit.key)!);
+      }
+      second = admit();
+      const witness = JSON.stringify(ledger.attempt);
+      admit();
+      expect(JSON.stringify(ledger.attempt), row.name).toBe(witness);
+    },
+  });
+  expect(first?.admitted, row.name).toBe(true);
+  return second!;
+}
+
+test("a requeued pass is admitted on what its run already built, SQLite agrees, and a lane that lacks room is still refused", async () => {
+  expect(new Ajv({ strict: true }).validate({ ...schema, $ref: "#/definitions/RetainedRunFixture" }, fixture)).toBe(true);
+  for (const row of fixture.cases) {
+    const expected = { neededMiB: row.neededMiB, admitted: row.admitted };
+    expect(sqlite(row), row.name).toBe(row.neededMiB);
+    expect(await play(row, true), row.name).toEqual(expected);
+  }
+  expect((await play(fixture.cases[0]!, false)).admitted, "the ledger merged only when the driver ends refuses the real run").toBe(false);
+});
```
