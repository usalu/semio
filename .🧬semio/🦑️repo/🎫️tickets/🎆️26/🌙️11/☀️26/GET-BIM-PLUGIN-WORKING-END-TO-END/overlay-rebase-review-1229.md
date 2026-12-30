# Overlay rebase review, 2026-12-29

Read-only review of the prepared overlay, current NEXT, captured NEXT in ~/.sbct/ccy where available, and current live. No source was changed or compiled. Hashes are SHA-256 prefixes of full files. Manifest records only captured prefixes; for the two merge cases captured NEXT bytes were recovered from ccy and independently match the captured prefixes. Recheck all inputs immediately before application.

## Seventeen NEXT changes

For NEXT rows, replace only that staged overlay path with current NEXT after checking current live still matches its captured manifest hash. The existing overlay matches the captured NEXT hash prefix; where ccy contains those bytes it also matches byte-for-byte. The two reconciliations preserve existing overlay edits and apply the exact patches below. Resolved labels alone do not imply additional overlay edits.

| # | Path | Captured NEXT / overlay | Current NEXT | Operation |
|---|---|---|---|---|
| 1 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs` | `1997d047c50047c6` / `1997d047c50047c6` | `d220be9474fc0b8a` | NEXT |
| 2 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🦀️.rs` | `0b7046fd79431ae4` / `0b7046fd79431ae4` | `c40383d51022f0ed` | NEXT |
| 3 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/📏️display/🧪️tests/🔣️fixtures/composite.json` | `7d1f050286a6d06e` / `7d1f050286a6d06e` | `db724f0ce3fbfdcb` | NEXT |
| 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | `ef6e0bdab45bb23d` / `ef6e0bdab45bb23d` | `5b4efd1539f04c5d` | NEXT |
| 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` | `7958f11df8447540` / `7fa186febcbdb5d2` | `ec7ba9755eb3704b` | Reconcile below |
| 6 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🦀️.rs` | `12e7cea97fb04381` / `12e7cea97fb04381` | `f931dffbe0149b59` | NEXT |
| 7 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs` | `c541c74d4cde0dc2` / `c541c74d4cde0dc2` | `d5349cfc77dba1f9` | NEXT |
| 8 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🧷️app/🦀️.rs` | `65b9b62147d77ef6` / `65b9b62147d77ef6` | `4f882e6efd8c2b82` | NEXT |
| 9 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🧪️tests/🔬️unit/🦀️.rs` | `a559aaaa62202605` / `a559aaaa62202605` | `8b1e9efc8c365ee9` | NEXT |
| 10 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🌿️gbxml/📐️geometry/🦀️.rs` | `da81a135c82f27c2` / `da81a135c82f27c2` | `1e8e2af75b28c4cb` | NEXT |
| 11 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏗️frame/🦀️.rs` | `203e9a1737351da2` / `203e9a1737351da2` | `f62d29d5a8305d41` | NEXT |
| 12 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🦀️.rs` | `5eb56f988f251ffe` / `5eb56f988f251ffe` | `7263a70b90015419` | NEXT |
| 13 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🧪️tests/🔬️unit/🦀️.rs` | `6320166637d90f94` / `6320166637d90f94` | `0e5c0782cf4ffea7` | NEXT |
| 14 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/📡️session/🧪️tests/🔬️unit/🦀️.rs` | `6fdc49e7283730e4` / `6fdc49e7283730e4` | `5104b5d270c794e6` | NEXT |
| 15 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🏘️street/🦀️.rs` | `5b04898a749d4ee3` / `5b04898a749d4ee3` | `35b4681fb15748b2` | NEXT |
| 16 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🦀️.rs` | `d2628252b6eefe91` / `d2628252b6eefe91` | `2f391a57df4240ea` | NEXT |
| 17 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs` | `8d5188625eae508c` / `657c478159553869` | `16046f5a0e8f7835` | Reconcile below |

## Exact reconciliations

The following are complete old-NEXT to current-NEXT patches. Apply each to the corresponding staged overlay only after verifying unique context; both patches affect lines unchanged in the overlay. Keep all overlay-only modifications.

### Row 5

```diff
--- captured NEXT
+++ current NEXT
@@ -135,7 +135,8 @@
     }
 
     pub fn seeded(authoring_seed: &str) -> Self {
-        Self { seed: authoring_seed.chars().filter(char::is_ascii_alphanumeric).take(8).collect(), minted: Vec::new() }
+        let digest = authoring_seed.strip_prefix("authoring-seed-").unwrap_or(authoring_seed);
+        Self { seed: digest.chars().filter(char::is_ascii_alphanumeric).take(8).collect(), minted: Vec::new() }
     }
 
     pub fn mint(&mut self, prefix: &str, taken: impl Fn(&str) -> bool) -> String {
```

Preserve overlay's `selection_outline_json: None` addition in `Canvas2dScene`.

### Row 17

```diff
--- captured NEXT
+++ current NEXT
@@ -744,7 +744,7 @@
     let mut carriers = Vec::new();
     for (lane_index, (key, payload)) in lanes.iter().enumerate() {
         if payload.is_empty() || inline[lane_index] {
-            let manifest = *key == semio_ui_scene::Canvas2dSceneLane::Layers.body_key() && payload.starts_with("[{\"id\":\"chunk:");
+            let manifest = *key == semio_ui_scene::Canvas2dSceneLane::Layers.body_key() && (payload.starts_with("[{\"id\":\"chunk:") || payload.starts_with("[{\"id\":\"index:"));
             carriers.push(if manifest { keyed_layers_carrier(key, payload)? } else { paged_text_carrier(key, payload)? });
             continue;
         }
```

Preserve overlay's content-defined chunking in `segment_lane`, owned scene API, reference iterator, refusal test, and error detail.

## Four hand-carried live paths

- Artifact editor trait: current live already supplies `admit_paged_file_action`, whereas overlay supplies `tool_job_unbuilt`, `mounted_action_refused`, and `history_edit_label`. Combine current live hook with those three overlay additions. Do not copy the stale full-file `_owner-fixes` or overwrite the hook. Check signatures and call sites before compiling.
- Document transfer scope: preserve live's new `librarySupersedeTargetV1` import and document-library branch. Retain the overlay's `shellHistoryProjectionAfterPatchV1` import, edited-history fallback and ownership recheck. The `persist()` operation in `~/.sbct/hand.py` expresses that latter change against live, with anchors requiring inspection before use.
- Shell actions: preserve live's `args: requested.args` in `documentSwitchAdmissionV1`; retain overlay's `inputRefusalShownV1` import and call, together with the carried input-ledger and program-dispatch changes. The two substitutions in `gestures()` operate on current live; check anchors and the gesture refusal tests.
- React test config: preserve live's two new automatic document-switch and library-supersede entries and add back `engineSuite("🔁️replaced-document")` immediately after `engineSuite("🔔️dropped-host-effects")`. Keep the corresponding carried test. The `stale()` function expresses this insertion.

The hand-carried snapshot contains hashes, not captured old live bytes; these are reviewed two-way operations, not a proof of a complete three-way merge. Review current live and every hand-carried path again before staging, including dependencies and tests. The hand scripts also write other overlay files and are not safe to run wholesale without reviewing all inputs.

## Handoff and limits

This review identifies a staged result but does not apply or validate it. Confirm the full 13,196-entry manifest and 85 snapshot inputs again, including live-only additions and deletions. The hub lock has independent live drift and requires the coordinator's dependency-graph reconciliation. The original reports identify additional build, xlsx, typecheck, browser, and behavioral validation gates; a clean textual rebase does not clear them. Keep deletion application separate and recheck each deletion against current live. Do not run `rebuild.sh`: it rewrites the overlay and can discard prepared work.

## Exact current-live diffs and hand-carried inventory, 11:31 UTC

These are proposed diffs only; each is against current live bytes at this review. Before use verify the full base hash shown and require every hunk to match exactly. Preserve the full surrounding current live files. They are not independent feature changes: retain the related overlay files and rerun their affected tests after staging.

### 1. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`

Current live SHA-256: `d0283eca7b14e6b23593af88285bc7803c58caa820ffa541afab02f0c4e047d8`. Overlay SHA-256: `3326356f2038b51633958771333e7c30c3c7e51152a1fab3323f3cfc79fa895c`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
@@ -106,6 +106,12 @@
     /// 📬️ Acknowledges an admitted mounted UI refresh, if this editor owns one.
     fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }
 
+    /// 🫥️ A mounted tool request is retired before a job was built from it, cancelled or refused: no work object will report it.
+    fn tool_job_unbuilt(_owner: &ArtifactInstanceOperationOwnerHandle, _command: &Self::Command, _instance_id: u32) {}
+
+    /// 🙅️ The dispatch of an action ended in a failure.
+    fn mounted_action_refused(_owner: &ArtifactInstanceOperationOwnerHandle, _action: &str, _instance_id: u32) {}
+
     /// 📏️ Quotes a pending preparation retry; unconfigured editors have no retry demand.
     fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }
 
@@ -172,6 +178,11 @@
     /// `EditorApp<Self>`, where the contract lives (default: none, the first operation labels a transaction row).
     fn tool_intent_kinds(_tool: &str) -> &'static [&'static str] {
         &[]
+    }
+    /// 🪧️ This editor's name of one edit's history row — forwarded verbatim to `ArtifactApp::history_edit_label` by
+    /// `EditorApp<Self>`, where the contract lives (default: none, the framework names the row).
+    fn history_edit_label(_snapshot: &Self::Snapshot, _command: Option<&LocalizedLabel>, _forwards: &[&Self::Mutation], _inverse: &[&Self::Mutation]) -> Option<LocalizedLabel> {
+        None
     }
     /// 📣️ This editor's fault notices — forwarded verbatim to `ArtifactApp::fault_notices` by `EditorApp<Self>`, where the
     /// contract lives (default: none).
```

### 2. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

Current live SHA-256: `9446ef52060557fff9db7eeefc6c32d3e2f481781e94c03bade246033faaf6ec`. Overlay SHA-256: `b76dff6832237ed70776e2857a70b31d3e5f8e966b5fe37b11afa103ce015b08`.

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

### 3. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts`

Current live SHA-256: `a62d2183d7b32d6f010a2778c848456c72ed94d91a30019a0c3dddf5b7110d11`. Overlay SHA-256: `437892b6a8d03ffc10b32926d3e9b128127fde27631a30a7012dd674b5b86b6f`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts
@@ -55,7 +55,7 @@
   inputDiagnosticV1,
   inputIdentitySettleNoticeTextV1,
   inputRefusalNoticeTextV1,
-  inputRefusalNotifiesV1,
+  inputRefusalShownV1,
   inputRefusalTextV1,
   inputRefusedV1,
   resolveUtilityActivationV1,
@@ -158,7 +158,7 @@
         if (ledger.settle(outcome) && outcome.kind === "refused") {
           const text = inputRefusalTextV1(entry.action, outcome, entry.provenance);
           if (level === "debug") console.debug(text); else console.warn(text);
-          if (!alreadyNotified && entry.action !== NOTE_SHELL_COMMAND_ACTION_ID && inputRefusalNotifiesV1(outcome, entry.provenance, entry.action) && refusalNoticeThrottleRef.current.admit(reason, performance.now())) {
+          if (!alreadyNotified && entry.action !== NOTE_SHELL_COMMAND_ACTION_ID && inputRefusalShownV1(outcome, entry) && refusalNoticeThrottleRef.current.admit(reason, performance.now())) {
             showTransientNoticeRef.current(inputRefusalNoticeTextV1(reason, uiLocaleRef.current), "info");
           }
         }
```

### 4. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`

Current live SHA-256: `57035e03cf116495fbbee2b4165795e74c827f866c2a9b1288fa634b9cc9001d`. Overlay SHA-256: `e998d762cbb49d231d6f839b383fb96148f17193e143eff7d4a15fa03eb50309`.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts
@@ -552,6 +552,7 @@
   uiSuite("🔤️text-advances"),
   uiSuite("📊️table-sort-header"),
   engineSuite("🔔️dropped-host-effects"),
+  engineSuite("🔁️replaced-document"),
   resolve(repoRoot, "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx"),
   elementSuite("🏛️ShellHost/🚑️guest-recovery", "🔁️notice-retry", "tsx"),
   engineSuite("🧱️world3d-merged-chunks", "tsx"),
```

The separate owner-fix for `admit_paged_file_action` is superseded by current live's `fn admit_paged_file_action(` immediately after `const FILE_ACTIONS`; the trait patch above preserves it. Do not copy the full `_owner-fixes` file. No other one of these four carried edits was found already present at its anchor. Current scope retains `librarySupersedeTargetV1`; current shell actions retains `args: requested.args`; current config retains both added live suites.

## Complete hand-carried overlay inventory

The 85 ordinary overlay files absent from the 13,196-path manifest equal the 85 keys in `live-merge-fixed.live.json` exactly, and all 85 overlay files are byte-identical to their corresponding `live-merge-fixed` files. No ordinary unlisted overlay path lacks a snapshot entry. A snapshot entry records a baseline hash; it is not evidence that an owner has authorized overwriting later live work. The separate top-level metadata `_MANIFEST.tsv` and `_DELETE.txt` are not source overlay paths. The only other top-level special content is the stale, separately excluded `_owner-fixes` trait copy described above; it is not in the 85-file snapshot and must not be copied.

Each row lists the snapshot's captured live SHA-256 prefix, current live prefix, and overlay prefix. `-` means no file. Paths are relative to the repository root.

| Path | Captured live | Current live | Overlay | Status |
|---|---|---|---|---|
| `🧰️framework/🔨️modules/🌱️value/✨️derive/🦀️.rs` | `41b1c0eb7a91990f` | `41b1c0eb7a91990f` | `b2470eff7e612993` | unchanged |
| `🧰️framework/🔨️modules/🌱️value/✨️derive/🧪️tests/❄️cold-owner/🦀️.rs` | `dda692765d063543` | `dda692765d063543` | `f43c7a720f4c1202` | unchanged |
| `🧰️framework/🔨️modules/🌱️value/✨️derive/🧬️retained-clone/🦀️.rs` | `c38105c4b948ade7` | `c38105c4b948ade7` | `2d7069789882dc67` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts` | `fbdd012d6fbd5b5a` | `fbdd012d6fbd5b5a` | `623d0945870a6e46` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` | `79cc87160eeaf4a9` | `79cc87160eeaf4a9` | `bae3195189c83992` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs` | `67680c0facb97a26` | `67680c0facb97a26` | `5e1dd4ff4ab926e4` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧪️framework-notices/🟦️.ts` | `0cd7990608539e59` | `0cd7990608539e59` | `090431bcc85fa39d` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json` | `675b1a62e3845a85` | `675b1a62e3845a85` | `e27db3f79f6137e9` | unchanged |
| `🧰️framework/🔨️modules/🎠️kernel/🧬️schema/🔣️framework-notices/🔣️.json` | `1338c04c94b2ee28` | `1338c04c94b2ee28` | `16422f14086ec991` | unchanged |
| `🧰️framework/🔨️modules/📐️geometry/🔺️triangulation/⚖️turn/🦀️.rs` | `-` | `-` | `ed6cec57d6910bf8` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🌐️locale/📜️script.ts` | `7c234ea7610fb225` | `7c234ea7610fb225` | `3579adc9b1793405` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs` | `d8229c6b99c16f8a` | `d8229c6b99c16f8a` | `b0a2aed00ed03930` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs` | `098d8e11d5ff36a0` | `098d8e11d5ff36a0` | `2f584020c75f228f` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🌍️world3d/🦀️.rs` | `dba1623404e0066f` | `dba1623404e0066f` | `4dfabafa3378cf63` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/📜️doc/🦀️.rs` | `0bf915c97cff496f` | `0bf915c97cff496f` | `0a7db8b44bfe2453` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧬️.json` | `46ef88d688bf3ef3` | `46ef88d688bf3ef3` | `59e7b64012ae33f8` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📚️component-exports/🟦️.ts` | `77dce98033d9a33a` | `77dce98033d9a33a` | `920e6dc208b301be` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/🌲️field-section-and-tree-nodes/🦀️.rs` | `3eeb2d70351b67e1` | `3eeb2d70351b67e1` | `8fc11991125ac478` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🌳️tree-props/🦀️.rs` | `921a36b33e30adde` | `921a36b33e30adde` | `08379bebb255374e` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🧾️fields/🦀️.rs` | `332d55a19c9e7e63` | `332d55a19c9e7e63` | `12a6509e161ac8fe` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🔦️tree-reveal.json` | `13c6b510b378ba68` | `13c6b510b378ba68` | `06f7e8284d5ca9c5` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧫️draft-commits/🔣️.json` | `-` | `-` | `d2f8e31ae0491075` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧾️typed/🟦️.ts` | `77b1ec167b8eb1f6` | `77b1ec167b8eb1f6` | `bbecbd8c561f8bb1` | unchanged |
| `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🔭️virtual-window/🟦️.tsx` | `ff99f027433f4b6f` | `ff99f027433f4b6f` | `925cf4cd3b798ba3` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🌱️genesis/🦀️.rs` | `0b740fc1757a8191` | `0b740fc1757a8191` | `631ea2171e7487b1` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts` | `6b103b206240f3d5` | `6b103b206240f3d5` | `91017d057e6f2067` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🫥️volatile-folder/🟦️.ts` | `-` | `-` | `c48fa6a01989efcb` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🫥️volatile-folder/🧪️tests/🟦️.ts` | `-` | `-` | `900c6c3f62702733` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🎯️inferred-field-and-config/🦀️.rs` | `06aeae2f0e7dd992` | `06aeae2f0e7dd992` | `1b2653636951c700` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🏁️driver/🦀️.rs` | `416cdd2db26095a4` | `416cdd2db26095a4` | `e255e941f44220c4` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🔄️field-update/🦀️.rs` | `69fcd74531bef141` | `69fcd74531bef141` | `6eb54a7a6fd5ce37` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🔑️dep-hash-and-failures/🦀️.rs` | `1f1d8cde7808a095` | `1f1d8cde7808a095` | `100386319cbac1e9` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🗄️cache-and-session/🦀️.rs` | `1ca0ce2312e1a6a4` | `1ca0ce2312e1a6a4` | `1273364078512bf3` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧮️cursor/🦀️.rs` | `5f7859652530331f` | `5f7859652530331f` | `a463fc8aebf9173c` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` | `e7f89ed8171e3572` | `57035e03cf116495` | `e998d762cbb49d23` | DRIFT: reconcile |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔁️replaced-document/🟦️.ts` | `-` | `-` | `4ffc9f6df9e99098` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs` | `3c8299b4aee3d0c4` | `3c8299b4aee3d0c4` | `405c07e4e13be2e0` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🫥️scopes/🦀️.rs` | `67380163bda096d2` | `67380163bda096d2` | `b7b4725068a5dbbb` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs` | `18e22de3dae80d9f` | `18e22de3dae80d9f` | `1aa16bef916ddd02` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` | `427d2ed09b2f0343` | `f563115a7b4c25a9` | `8323b29e4bda6e13` | DRIFT: reconcile |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx` | `efef9061e5f994fa` | `efef9061e5f994fa` | `c9f8afab2d06b7ad` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts` | `4a8b7c07bcbc17ec` | `4a8b7c07bcbc17ec` | `f3ef342ee88d6814` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🧪️tests/👆️gesture-refusals/🟦️.test.ts` | `-` | `-` | `a950bfade0e420ae` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🧫️fixtures/👆️gesture-refusals/🔣️.json` | `-` | `-` | `274ee22a6566721f` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` | `a68d1abbf4d3ea82` | `9446ef52060557ff` | `b76dff6832237ed7` | DRIFT: reconcile |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts` | `ec96e569ac67a49e` | `ec96e569ac67a49e` | `3b88f243838a6f9e` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts` | `2576b1d48147b29c` | `a62d2183d7b32d6f` | `437892b6a8d03ffc` | DRIFT: reconcile |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` | `c19c79e605d6bcee` | `c19c79e605d6bcee` | `8d62d3e896404e6a` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts` | `d9578f1ea267b7af` | `d9578f1ea267b7af` | `7a95bfd7e73e12d2` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧱️built-node-stores/🟦️.ts` | `9ad7577aaa60fddc` | `9ad7577aaa60fddc` | `249c36610a06e302` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🟦️.ts` | `626492936ce09fd1` | `626492936ce09fd1` | `6ba80560e38cc27d` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/⌨️settings-keybindings/🟦️.tsx` | `6dca8c000a36bf24` | `6dca8c000a36bf24` | `6dd741dff4f08d5c` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/⚙️settings-general/🟦️.tsx` | `ab9967d88c9649df` | `ab9967d88c9649df` | `5c4e7b5e520e83dc` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🧪️tests/🧩️component/🟦️.tsx` | `2f29f014d27c0e6e` | `2f29f014d27c0e6e` | `762ae93bb453595d` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts` | `afb4c9c7cccd19a6` | `afb4c9c7cccd19a6` | `39efd72f7fbb6812` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🦀️.rs` | `e123f8dd86648573` | `e123f8dd86648573` | `473cc2d3098ade2d` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎨️paint/🟦️.ts` | `88bf25a83ec94349` | `88bf25a83ec94349` | `b1d25e0da91df777` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧪️path-paint/🦀️.rs` | `ddac84f714e93e9b` | `ddac84f714e93e9b` | `0f1603887ac2f9f8` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎨️paint/🔣️.json` | `28e9672fbd621dbc` | `28e9672fbd621dbc` | `4b16f54628a9eef4` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts` | `44fc71cc9fbef44a` | `44fc71cc9fbef44a` | `0ff0b9898f5cc7f0` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/fault-notices.test.ts` | `e8810de01c216156` | `e8810de01c216156` | `4fe1525a5521e206` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts` | `0cf5be420a198fbb` | `0cf5be420a198fbb` | `e12768d7c5b5aa1f` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🧪️deferred.test.ts` | `c5de2b9e191289c8` | `c5de2b9e191289c8` | `f6ee7864e649d013` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | `9be6eaca672a6dce` | `9be6eaca672a6dce` | `7b18f1d4f32bd500` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/🔔️typed-operation-fault-notices.json` | `0945a91f25912929` | `0945a91f25912929` | `f65868324bf3c60d` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` | `8c84dfa7764673c0` | `8c84dfa7764673c0` | `b2d88fcdd8fdab79` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx` | `1a183782c2c42cbd` | `1a183782c2c42cbd` | `a4975b796bed680c` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🧪️input-kinds/🟦️.tsx` | `cbd6eb39bc5cb314` | `cbd6eb39bc5cb314` | `cc756384d801e7cf` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧠️short-answer-window/🟦️.tsx` | `1c0283e434160fc5` | `1c0283e434160fc5` | `505da162f74d9be4` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧰️tree-windows-test-kit/🟦️.tsx` | `368ccc9d033853f0` | `368ccc9d033853f0` | `0460b1e7166ac704` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` | `51b6895398fa4163` | `51b6895398fa4163` | `6a3c0674fd62c013` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts` | `784495ea541db4ea` | `784495ea541db4ea` | `49e8af50071ae3a8` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts` | `252fc95f09985691` | `252fc95f09985691` | `50e1035191095ce6` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx` | `05374696bb816f7e` | `05374696bb816f7e` | `6c2286007194e44e` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🗣️person-refusals/🔣️.json` | `-` | `-` | `03d8362652b747e7` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧪️tests/🗣️person-refusals/🟦️.test.ts` | `-` | `-` | `9876730ef8f5e42c` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs` | `7e5d9d7175cb3334` | `7e5d9d7175cb3334` | `19eb2dade709cb8e` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` | `4c34f916124cf315` | `4c34f916124cf315` | `4c34f916124cf315` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` | `873ea85225d33131` | `873ea85225d33131` | `b6ee633175d79143` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` | `da2a1e19f737fe79` | `da2a1e19f737fe79` | `da2a1e19f737fe79` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/📸️fields/🦀️.rs` | `f52508cb5e0abc9c` | `f52508cb5e0abc9c` | `5487806b79e44fb5` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` | `bb1b94d606ef9f28` | `d0283eca7b14e6b2` | `3326356f2038b516` | DRIFT: reconcile |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` | `4b5a22b25cbd6dfc` | `4b5a22b25cbd6dfc` | `ee8a300935bda268` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/🔏️pack-authority-and-publication/🦀️.rs` | `0135bf695bde0bc3` | `0135bf695bde0bc3` | `ff93b32a32e1f225` | unchanged |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🦀️.rs` | `58fc7c1b695d62f6` | `58fc7c1b695d62f6` | `12a959d379b00648` | unchanged |

Any new, removed, or changed path or hash invalidates this inventory; rescan immediately before application. The two lock/manifest and four live paths need coordinator integration and validation, as stated above.

## Fifth live drift: document load effects

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` changed again after the earlier review. Current live SHA-256 `f563115a7b4c25a912619291cdd4c0bc5be4a7fc99800e187c9b1f84591727f7`. Preserve its portable-catalog file ownership, selection, and cleanup updates, including the conditional refusal cleanup. Add the two carried file-subject refusal arguments against current live, conditional on retaining the overlay change to `settledFaultNoticeV1` that accepts that argument. This is a proposed patch only; check the current hash and retest file refusal and catalog flows before staging.

```diff
--- current-live/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
+++ proposed/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts
@@ -445,7 +445,7 @@
     try {
     await sendNaturalFilesToActionV1({
       spec: fileAction, actionId: importAction || "importSnapshot", args: encodePackValue(args ?? {}), namedArgs: (fileName) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), fileName, language: currentShellLocaleV1() }), batchArgs: (files) => encodePackValue({ ...(args as Readonly<Record<string, unknown>> | undefined), files }), instanceId: baseSession.instanceId,
-      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
+      send, files, word: (told) => settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current, "file"), show: (words) => showTransientNoticeRef.current(words.text, words.kind, words.code),
       notify: (notice, name, options) => transfers.notifyDocumentTransfer(notice, name, notice === "import-cancelled" ? "info" : "error", options),
       track: (name) => transfers.trackDocumentTransfer(name, baseSession.pluginId),
       current: () => isCurrentEffectOwner(effectOwner) && (actor === null
@@ -747,7 +747,7 @@
     if (withdraw.signal.aborted) return;
     const refusal = documentLoadCancelledV1(error, running) ? null : programRefusalV1(error);
     if (refusal !== null) {
-      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current);
+      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current, "file");
       showTransientNoticeRef.current(notice.text, notice.kind === "fatal" ? "error" : notice.kind, notice.code);
       return;
     }
```
