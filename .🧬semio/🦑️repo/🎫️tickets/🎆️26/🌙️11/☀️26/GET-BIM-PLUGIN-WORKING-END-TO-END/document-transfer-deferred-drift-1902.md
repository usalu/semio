# Deferred document transfer continuation

## `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Plan ac-deferred prior live SHA-256 `e731d82b1997e5a524566bd8d539ec8a97960bb1bff1fdeb0f2255a2d39d02cf`; current live SHA-256 `0b6f55b17c918354959c351c447d0afba075fd0ec79726d795058470a33f6f24`; plan ac-deferred proposed SHA-256 `0f8298e1ed12056f3cbe1e2a0cb2e90f71518ed7efa15ab0a56f92467635df3d`; current NEXT SHA-256 `f9c3eb0ca7312c3d52489918187a7609ed4d583ae67e3836c1484b9d38b51d82`; new proposed SHA-256 `023404f473fbb79585b0ddabc634c7583fcc35faf1c6853f2c310b6273015253`.

The descriptor pins the previous live and proposed values above. Current live includes later owner changes to publication/adoption, browser write settlement and save custody, plus the prior external abort-signal argument. It does not contain the deferred history import or retirement check. Both exact old patch anchors occur once; the following is the complete current-live-to-new-proposed diff and preserves every other byte of the newer file.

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

The existing descriptor’s three live dependency pins remain exact: `🛠️ShellHelpers/🔩️plumbing/🟦️.ts` `2b0d6cbdaa2f0d5b306c6c82df15b4de6c0ce5c0daec76cb6a4840e1c6ff81a9` exposes `shellHistoryProjectionAfterPatchV1(current, patch: HistoryPatch, replace)`; `🔌️PluginRuntime/🧷️handle-contract/🟦️.ts` `cb071ffc693177792733ec326eba32efb85adf0de69f30b9c358445636c2f82a` exposes `readHistory(instanceId): Promise<HistoryPatch>`; `🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts` `8cf2facc911317bd8ea69c7671f6eb4990774447ea53f128bb94f3eb342b7cba` accepts the fourth optional `AbortSignal`. For the new live owner behavior, add rechecks for `🏛️ShellHost/📂️picked-file-opening/🟦️.ts` `a8f805287d5b77f41c3b9032c83d5687ee0585437e1568027c86cd2ae1679039` (four-argument commit/adopt contract), `🛠️ShellHelpers/💾️natural-save-settle/🟦️.ts` `e092c78251682e9657cb61b8ed423dd93245549566dd0562d450dc633d9ff3c7` (`saveNewestRevisionV1`), and `🏛️ShellHost/🗂️local-catalog/🟦️.ts` `46829a39ddd4d474ec60e7056d4e4e45b8bfa1c8e21e997c0ed8fec204cdc119` (write deadline). Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`. These three are not in ac’s staged objects. They are targeted custody pins, not a complete import graph.

In-memory Bun TSX parsing of the exact proposed SHA passed (`20261229T190233144Z-50724-dbu5so`); it is not a typecheck or behavior test. The final closure should run retirement fixtures `🏛️ShellHost/🚪️program-retirement/🧪️tests/🟦️.ts`, existing supersede cancellation `🏛️ShellHost/🗃️browser-documents/🧪️tests/browser-production-actions.test.ts`, adoption flow `🏛️ShellHost/📥️open-and-bind/🧪️tests/🟦️.test.ts`, and `🛠️ShellHelpers/🧪️tests/🧪️natural-save-settle/🟦️.ts`, plus a mounted/real scenario that verifies edited history is kept, read failure is conservative, cancellation or owner change prevents persistence, and new adopted/saved sessions are not destroyed. Existing fixture selection alone does not establish that full interaction. No source, stage or preflight was edited.
