# Input ledger ab drift 18:09

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts`

Plan ab prior live SHA-256 `4a8b7c07bcbc17ecc540c598cfafcf2a269b78484e2c3c02941dbbf400648c70`; current live SHA-256 `abaab8c10470f6f7e9c34ebe00912271e56126d9d981759cb5ed6dcad6d05db7`; plan ab proposed SHA-256 `f3ef342ee88d6814aa8eff84220024fd7e41e3ce210ab6bf69af15f3af923618`; current NEXT SHA-256 `dfee473034cd9b645599f3d9ce5b7401d772963e2719026acbd50386f628c91e`; new proposed SHA-256 `81cd3439c98eff90081a05fa2952b1870d4fe7350a65e6283d36d18e87950f99`.

The exact prior base is recovered by reversing only the four queue-head edits from live; its full SHA-256 matches ab/06's pinned base. The new proposal applies precisely those owner edits to the immutable ab overlay. This preserves the new head-index compaction and per-path queue semantics while retaining the reviewed gesture-refusal additions. The patch below is current live to proposed; no live source was changed.

The proposal retains the exported `inputOriginNotifiesV1` required by live dispatch and `inputRefusalToldV1(entry, code, declared)` and its optional gesture entry state required by the previously reviewed deferred dispatch (`renderer-aa-transition-1641.md`). Those are source-level checks, not a typecheck or runtime acceptance. NEXT has a different ledger digest and is not assumed to be the baseline or this proposal.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts
@@ -256,6 +256,23 @@
   return inputOriginNotifiesV1(origin) || COMMITTING_GESTURES_V1.has(action);
 }
 
+/** 👆️ Whether a refused input is told as a notice. A control's refusal always is. A gesture's is told once per gesture and
+ * code: a press opens a gesture and a release ends it. While the pointer only moves, only a refusal with a declared notice is
+ * told, so a moving pointer never floods. */
+export function inputRefusalToldV1(entry: Pick<InputLedgerEntryV1, "provenance" | "gesture">, code: string, declared: boolean): boolean {
+  if (inputOriginNotifiesV1(entry.provenance.origin)) return true;
+  const gesture = entry.gesture;
+  if (gesture === undefined || gesture.told.has(code) || (!declared && gesture.moving)) return false;
+  gesture.told.add(code);
+  return true;
+}
+
+/** 📣️ Whether a refused input is shown with its reason's notice: a control's always, and a gesture's once when its press or release is refused, since what it committed is lost. */
+export function inputRefusalShownV1(outcome: Extract<InputOutcomeV1, { kind: "refused" }>, entry: Pick<InputLedgerEntryV1, "provenance" | "gesture" | "action">): boolean {
+  if (entry.gesture === undefined) return inputRefusalNotifiesV1(outcome, entry.provenance, entry.action);
+  return !entry.gesture.moving && INPUT_REFUSAL_NOTIFIED_V1[outcome.reason] && inputRefusalToldV1(entry, outcome.reason, false);
+}
+
 export function inputRefusalNotifiesV1(outcome: Extract<InputOutcomeV1, { kind: "refused" }>, provenance: InputProvenanceV1, action = ""): boolean {
   return inputActionNotifiesV1(provenance.origin, action) && INPUT_REFUSAL_NOTIFIED_V1[outcome.reason];
 }
@@ -275,7 +292,7 @@
 //#endregion 🚦️Outcome
 
 //#region 📒️Ledger
-export type InputLedgerEntryV1 = Readonly<{ provenance: InputProvenanceV1; controllerId: string; action: string }>;
+export type InputLedgerEntryV1 = Readonly<{ provenance: InputProvenanceV1; controllerId: string; action: string; gesture?: Readonly<{ told: Set<string>; moving: boolean }> }>;
 
 export type InputLedgerCensusV1 = Readonly<{
   issued: number;
@@ -344,6 +361,15 @@
   const closed = new Map<number, { readonly entry: InputLedgerEntryV1; readonly outcome: InputOutcomeV1 }>();
   const waiters = new Map<number, ((outcome: InputOutcomeV1) => void)[]>();
   let waiterCount = 0;
+  const gestures = new Map<string, { readonly told: Set<string>; ended: boolean }>();
+  const gestureOf = (window: string, action: string, args: unknown): NonNullable<InputLedgerEntryV1["gesture"]> => {
+    const moving = /PointerMove$|Hover|Camera/u.test(action) || (args as { phase?: unknown } | null | undefined)?.phase === "stream";
+    const phase = /PointerDown$/u.test(action) ? "press" : moving || /DoubleClick$/u.test(action) ? "within" : "release";
+    let gesture = gestures.get(window);
+    if (gesture === undefined || phase === "press" || (phase === "release" && gesture.ended)) gestures.set(window, (gesture = { told: new Set(), ended: false }));
+    if (phase === "release") gesture.ended = true;
+    return { told: gesture.told, moving };
+  };
   const counts = { issued: 0, applied: 0, superseded: 0, refused: freshRefusalCounts() };
 
   const record = (entry: InputLedgerEntryV1, outcome: InputOutcomeV1 | null): InputLedgerRecordV1 => ({ inputSeq: entry.provenance.inputSeq, controllerId: entry.controllerId, action: entry.action, origin: entry.provenance.origin, windowId: entry.provenance.windowId, causedBy: entry.provenance.causedBy, outcome });
@@ -366,7 +392,7 @@
         causedBy: given?.causedBy ?? defaults?.causedBy ?? null,
         origin: given?.origin ?? defaults?.origin ?? "user",
       };
-      const entry: InputLedgerEntryV1 = { provenance, controllerId: action.controllerId, action: action.action };
+      const entry: InputLedgerEntryV1 = { provenance, controllerId: action.controllerId, action: action.action, ...(provenance.origin === "gesture" ? { gesture: gestureOf(`${action.controllerId}/${provenance.windowId}`, action.action, action.args) } : {}) };
       open.set(nextSeq, entry);
       counts.issued += 1;
       return entry;
@@ -502,6 +528,8 @@
   return typeof raw === "number" && Number.isSafeInteger(raw) && raw >= 0 ? raw : null;
 }
 //#endregion 🔢️VersionedRegister
+
+export const GENERAL_REFUSAL_LABEL_V1 = { en: "The action could not be carried out. Nothing was changed.", de: "Die Aktion konnte nicht ausgeführt werden. Es wurde nichts geändert." } as const;
 
 //#region 🔔️RefusalNotice
 /** 🗣️ Notice text per reason, authored in the unit that decides the refusal (the `🔀️surface-switch` rule):
```
