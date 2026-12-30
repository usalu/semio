# Deferred document transfer drift — 03:21 UTC

Read-only comparison. The exact descriptor base was recovered from pool-0 and hashes to `2ba18580b40e4a9e42a376422557d1f4f574f09b31a41d11ea7f69ebed222870`; pool-1 and live both hash to `522f7e50801ffdbfeb167ac71d08f8c83fbaad1451f5317962ea1a0f7c558aa3`. Applying the previously reviewed report diff to pool-0 produces the pinned deferred after `8faee4fcd63d4b98e30320e8955fa0062b043175013197c0ef39eb9e20fe9a24`; applying the same uniquely anchored hunks to live produces `b01d60dc79ef95ae9a12988b52dedb43c5e8f708ef31de5d6e06bc0c64490833`. The report identity is `ad10e5606ec9ba29d79c7bb6f15501c0247f5a55a2bc9a1bfe5c9ae865db013c`, matching the descriptor. These are source identities, not runtime receipts or a validated build.

Live independently captures the host plugin/app/instance and the target handle/plugin/app/instance, rechecking ownership after file picking and after the supersede gate. The proposed replay preserves those checks byte for byte. It separately retains retirement history readback and its post-await owner/cancellation recheck, and passes the cancellation signal to the kept-file supersede gate. Text review cannot prove either runtime identity stays valid under asynchronous changes; exercise both host and target replacement plus retirement and cancellation at integration.

The other deferred live bases matched the descriptor when read: document-load-effects `eecac6e62a2ecf70b3b28644725b01f48df1f2c52325c7bda350ac5e5b01b32a`, program-dispatch `714e7dc0c62541794a98ba59567a653912d7e9625461786bdbfa306095c18ddb`, and supersede `242ac50b2fe03d5ba72541ed9327a50dc7cdb612c0a6dd666cfa42547784535d`. Recheck every source, report, dependency and descriptor pin before use. No source, descriptor, stage, plan or queue was changed; no compilation or runtime test was run.

## Current live to candidate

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
@@ -620,7 +621,10 @@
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
@@ -904,7 +908,7 @@
   /** 📂️ Reopens the kept archive and exact selected surface under its persisted document identity. */
   const openKeptFile = async (document: LocalDocument, signal: AbortSignal, show = true): Promise<boolean> => {
     if (folderStoreRefusedV1(documentLibraryModeV1(core.localDataDir), "openKeptFile")) return false;
-    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow()) || signal.aborted) return false;
+    if (signal.aborted || !(await supersedeGateV1(core.sessionRef).allow(signal)) || signal.aborted) return false;
     if (!beginDocumentTransferV1(transferInFlightRef)) {
       notifyDocumentTransfer("transfer-busy", document.name, "info");
       return false;
```
