# Document transfer ab drift

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Plan ab prior live SHA-256 `9446ef52060557fff9db7eeefc6c32d3e2f481781e94c03bade246033faaf6ec`; current live SHA-256 `e731d82b1997e5a524566bd8d539ec8a97960bb1bff1fdeb0f2255a2d39d02cf`; plan ab proposed SHA-256 `dd68e638437ed81fcc6afc695de6e0f13344521bb431b45c19fdfba70f778bf7`; current NEXT SHA-256 `f9c3eb0ca7312c3d52489918187a7609ed4d583ae67e3836c1484b9d38b51d82`; new proposed SHA-256 `0f8298e1ed12056f3cbe1e2a0cb2e90f71518ed7efa15ab0a56f92467635df3d`.

The full pinned base is reconstructed exactly in memory by removing only the fourth `externalSignal` argument from the current live call to `supersededForNewDocumentV1` (one occurrence). Base to ab adds the following import and retirement history check; base to live adds that signal argument. The proposed bytes combine both, preserving the concurrent owner cancellation path and its existing post-call check.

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
@@ -588,7 +589,10 @@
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

The ab change is behaviorally separate from the new signal argument and may be carried in a later reviewed source stage if its owning closure and all base rechecks permit it. Current live provides `shellHistoryProjectionAfterPatchV1(current, patch: HistoryPatch, replace)` in `🛠️ShellHelpers/🔩️plumbing/🟦️.ts:81` (SHA-256 `2b0d6cbdaa2f0d5b306c6c82df15b4de6c0ce5c0daec76cb6a4840e1c6ff81a9`), `PluginWasmHandle.readHistory(instanceId): Promise<HistoryPatch>` in `🔌️PluginRuntime/🧷️handle-contract/🟦️.ts:147` (SHA-256 `cb071ffc693177792733ec326eba32efb85adf0de69f30b9c358445636c2f82a`), and the four-argument `supersededForNewDocumentV1(..., signal?: AbortSignal)` in `🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts:143` (SHA-256 `8cf2facc911317bd8ea69c7671f6eb4990774447ea53f128bb94f3eb342b7cba`). None of these three paths is modified by ab. The additional read rechecks cancellation and owner custody after awaiting and treats a read rejection conservatively as edited. Recheck those dependency bytes and the complete proposed SHA before use; these are source-level signature checks, not a successful typecheck or proof that omitting the behavior from a larger BIM closure is safe. Run the normal selected type and behavior gates for the final cut. No source or stage was changed.
