# Combined ag deferred transfer continuation and cancellation

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Plan ag-deferred prior live SHA-256 `33ae704c404591bd7a97557b1c27753e61ebdf9e5ce7b251e27b45ec162db82b`; current live SHA-256 `2ba18580b40e4a9e42a376422557d1f4f574f09b31a41d11ea7f69ebed222870`; plan ag-deferred proposed SHA-256 `82f6e12f408998f385a4e15fbde28f8571e05364877284d399e1cdadd3ecbfca`; current NEXT SHA-256 `f9c3eb0ca7312c3d52489918187a7609ed4d583ae67e3836c1484b9d38b51d82`; new proposed SHA-256 `8faee4fcd63d4b98e30320e8955fa0062b043175013197c0ef39eb9e20fe9a24`.

This combines the reviewed retirement changes from [20:44](document-transfer-ag-deferred-drift-2044.md) and the caller signal change from [20:48](open-caller-signal-diff-2048.md), anchored to the 19:30 descriptor. All other current live bytes are preserved.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
@@ -46,6 +46,7 @@
 import { autosaveReleaseV1, releasedDocumentsV1, documentNameV1, freeDocumentNameV1 } from "../../🗂️local-documents/🟦️.ts";
 import { keepArtifactOpeningV1 } from "../../🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts";
 import { uniqueLibraryAttachmentV1 } from "../../🪟️spawned-program/document-owner.ts";
+import { shellHistoryProjectionAfterPatchV1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
 import { programHistoryKeyV1, programHistoryProjectionV1, programTimeTravelActiveV1, spawnedProgramViewStateV1, spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
 import { shellUncommittedEditCountV1 } from "../../🏁️operation-settle/🟦️.ts";
 import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
@@ -615,7 +616,10 @@
     if (entries.length === 0) {
       const identity = await owner.handle.readAppDocumentIdentity(owner.session.instanceId);
       if (task.signal.aborted || !held()) throw task.signal.reason ?? new Error("program-retirement.owner-stale");
-      const touched = owner.session.documentInitialized === true || Object.values(programHistoryProjectionV1(core.historyStore.get(), programHistoryKeyV1(owner.session), EMPTY_SHELL_HISTORY_PROJECTION_V1).entries).some(entry => entry.kind === "mutation" && entry.applied !== false);
+      const edited = (entries: (typeof EMPTY_SHELL_HISTORY_PROJECTION_V1)["entries"]): boolean => Object.values(entries).some(entry => entry.kind === "mutation" && entry.applied !== false);
+      const touched = owner.session.documentInitialized === true || edited(programHistoryProjectionV1(core.historyStore.get(), programHistoryKeyV1(owner.session), EMPTY_SHELL_HISTORY_PROJECTION_V1).entries)
+        || (await owner.handle.readHistory?.(owner.session.instanceId).then(history => edited(shellHistoryProjectionAfterPatchV1(EMPTY_SHELL_HISTORY_PROJECTION_V1, history, true).entries), () => true)) === true;
+      if (task.signal.aborted || !held()) throw task.signal.reason ?? new Error("program-retirement.owner-stale");
       if (!programRetirementKeepsDocumentV1(core.localDataDir, identity.parent_document_id, touched)) return;
       await keepOrReattachProgramDocument({ handle: owner.handle, app: owner.session.app }, owner.session.instanceId, owner.name === owner.session.app.id ? "" : freeDocumentNameV1(owner.name, core.localCatalogRef.current.documents), task, core.sessionRef.current, held);
       await core.documentAttachmentLane(owner.handle, owner.session.instanceId).drain();
@@ -899,7 +903,7 @@
   /** 📂️ Reopens the kept archive and exact selected surface under its persisted document identity. */
   const openKeptFile = async (document: LocalDocument, signal: AbortSignal, show = true): Promise<boolean> => {
     if (folderStoreRefusedV1(documentLibraryModeV1(core.localDataDir), "openKeptFile")) return false;
-    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow()) || signal.aborted) return false;
+    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow(signal)) || signal.aborted) return false;
     if (!beginDocumentTransferV1(transferInFlightRef)) {
       notifyDocumentTransfer("transfer-busy", document.name, "info");
       return false;
```

The standalone caller test extracted the actual `openKeptFile` with the TypeScript parser and exercised the candidate gate: it failed before the caller change and passed two cases and five assertions afterward (runs `20261229T204833202Z-73783-bz4w7o` and `20261229T204842948Z-74199-flmh36`). This is a light synthetic port test, not a mounted browser or typecheck. The gate is separately owned and must be pinned and rechecked along with all other deferred dependencies. The retirement scenarios and the independently changed loader also require their separate review and final integration checks.

The full displayed diff was applied to the pinned live bytes in memory, producing the stated combined SHA-256; Bun TSX parsing and explicit presence checks for the cancellation and retirement guards passed (`20261229T205227933Z-84346-t4e0v1`). This is syntax and structural evidence, not a typecheck or browser execution. No live source, stage, plan or process was changed.
