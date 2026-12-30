# Deferred document transfer continuation at 19:30

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Plan ac-deferred prior live SHA-256 `0b6f55b17c918354959c351c447d0afba075fd0ec79726d795058470a33f6f24`; current live SHA-256 `33ae704c404591bd7a97557b1c27753e61ebdf9e5ce7b251e27b45ec162db82b`; plan ac-deferred proposed SHA-256 `023404f473fbb79585b0ddabc634c7583fcc35faf1c6853f2c310b6273015253`; current NEXT SHA-256 `f9c3eb0ca7312c3d52489918187a7609ed4d583ae67e3836c1484b9d38b51d82`; new proposed SHA-256 `82f6e12f408998f385a4e15fbde28f8571e05364877284d399e1cdadd3ecbfca`.

The descriptor refers to the previous reviewed before/after hashes. The latest live bytes retain the fourth `externalSignal` argument, and do not contain the deferred history import or retirement check. Both exact patch anchors occur once. The previous full live bytes were not retained among the searched stage objects, so the intervening owner change is not independently reconstructed here; the following complete current-live-to-new-proposed diff preserves all other current bytes, whatever that change was.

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

All six dependency pins reported in [the previous review](document-transfer-deferred-drift-1902.md) were rehashed and still match (`20261229T192958844Z-33036-bsnbss`): history plumbing, plugin handle contract, supersede helper, picked-file opening, natural-save settle and local catalog. Their signatures and exact hashes are unchanged; these targeted pins are not a complete import graph. The exact proposed full SHA passed an in-memory TSX parse (`20261229T193018626Z-34617-cl7xrz`); this is not typechecking, mounted behavior or browser proof. Run the retirement, supersede, adoption, natural-save and custody scenarios named in the previous review against the final closure. Recheck full current and dependency hashes before use. No source, stage, plan or process was modified.
