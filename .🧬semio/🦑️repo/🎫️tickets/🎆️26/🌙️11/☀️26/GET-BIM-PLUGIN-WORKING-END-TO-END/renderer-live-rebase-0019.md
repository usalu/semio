# Renderer live rebase — 00:19 UTC

Exact current-live hunks preserve all other current bytes. The loader carries only three file-subject fourth arguments; the ledger carries the five previously reviewed gesture-refusal hunks. Each original old hunk matched exactly once. Prior live bytes were not reconstructed, so intervening owner changes are retained but not independently attributed. NEXT is independently hashed and not used as base. Recheck all current hashes and staged dependencies before applying. No source, stage, plan, queue, browser or build mutation.

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`

Prior reviewed live SHA-256 `48818550dfb551364670b58942f0e748ee6b153f23db31efd3ccec14c23fbd02`; current live SHA-256 `241327de5e8d90d1d69a2ab6e36d7680bb1547ab4cddf981ba28d8f301f645f4`; prior reviewed proposed SHA-256 `225be76e93c3fb036b7d5a54f813184e2fa49c330fdc83153370756082a86a6b`; current NEXT SHA-256 `dc7e26250497f43cd23e4d816126c9e82b9ad4b225fe38ccc1abdc5948f6b4d9`; new proposed SHA-256 `9ec80e74223439a8b3c69f3c9f2f6c3a796b767de68be77e6dcbfcb658ec42d5`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -480,7 +480,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -774,7 +774,7 @@
             const terminalFault = typedOperationFaultError(fault);
             const refusal = !running.aborted && ownerCurrent() ? programRefusalV1(terminalFault) : null;
             if (refusal !== null) {
-              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
               showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
               reportedTerminalFault = terminalFault;
             }
@@ -860,7 +860,7 @@
     if (withdraw.signal.aborted || !ownerCurrent() || error instanceof ImportPickUnconfirmedV1 || (reportedTerminalFault !== undefined && error === reportedTerminalFault)) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts`

Prior reviewed live SHA-256 `abaab8c10470f6f7e9c34ebe00912271e56126d9d981759cb5ed6dcad6d05db7`; current live SHA-256 `36a6450189edce34aee8ab31398be8d40300ccd1d8fc5f7ec8cdfcb8aacd9236`; prior reviewed proposed SHA-256 `81cd3439c98eff90081a05fa2952b1870d4fe7350a65e6283d36d18e87950f99`; current NEXT SHA-256 `dfee473034cd9b645599f3d9ce5b7401d772963e2719026acbd50386f628c91e`; new proposed SHA-256 `bc0f216e73454aa3d3c8c2afab50626083d709a3f67af4699637e36addef3f2d`.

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
