# ag deferred transfer continuation — 20:44 UTC

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Plan ag-deferred prior live SHA-256 `33ae704c404591bd7a97557b1c27753e61ebdf9e5ce7b251e27b45ec162db82b`; current live SHA-256 `2ba18580b40e4a9e42a376422557d1f4f574f09b31a41d11ea7f69ebed222870`; plan ag-deferred proposed SHA-256 `82f6e12f408998f385a4e15fbde28f8571e05364877284d399e1cdadd3ecbfca`; current NEXT SHA-256 `f9c3eb0ca7312c3d52489918187a7609ed4d583ae67e3836c1484b9d38b51d82`; new proposed SHA-256 `4d59d9b423f23907cd48ee08f80ac96e0644166d082e3bd1a46b3c65796d8e13`.

The descriptor pins the previous before/after hashes. The latest live bytes retain the fourth `externalSignal` argument but lack the deferred history import and retirement check. Both exact prior patch anchors occur once. This complete current-live-to-new-proposed diff preserves all other live bytes. The previous full live bytes were not retained among the searched stage objects, so the intervening owner change is not independently reconstructed here.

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
```

All six currently pinned live dependencies matched when observed (`20261229T204240626Z-59896-038cgk`); both ag staged dependencies matched (`20261229T204308575Z-61152-ycbhux`). Program-dispatch matches its deferred base, but document-load-effects has independently drifted to `48818550dfb551364670b58942f0e748ee6b153f23db31efd3ccec14c23fbd02` from `91c1ad4fd1f35258e9f562422d2c26c09d1dde468f62d6a772e451631de1a573`. The combined follow-up remains blocked until that loader is independently reviewed and all inputs rechecked. The supersede helper is under separate active ownership and may change again.

In-memory Bun TSX parsing of the exact proposal passed (`20261229T204323034Z-61663-b83ho3`). This is not a typecheck, mounted behavior or browser proof. Run the retirement, supersede, adoption, natural-save and custody scenarios named in [the previous review](document-transfer-deferred-drift-1902.md) against the final closure. Recheck all full hashes and dependencies before use. No source, stage, plan or process was modified.
