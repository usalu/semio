# Live files set back to HEAD at 14:43 (2026-12-23)

Blocker g1-m15-402, found by the energy session. 142 tracked files of the framework and BIM have a modification time between 14:35 and 14:55; 64 of them are byte-equal to HEAD (written 14:43 to 14:44, 41 of them BIM). HEAD is from 14:15 local time and may lack work of this Mac, whose sync received but did not publish that day (`sync-publish-stopped-1223.md`). The cause of the reset is not proven.

Not affected: `~/.frz`, `~/.l` and with them the 1223e build (outside the repository).

## Lost for sure
Lines that the carry-over of 13:38 to 14:00 had added (backups `~/.frz/lv0`, `lv1`, `lv2`, `lv`, each with `a` before and `b` after) and that live lacks. "RESET" = byte-equal to HEAD now, "edited" = differs from HEAD, so the line may also have been replaced on purpose.

```
== BIM: lines the carry-over added that live lacks now
lv0 edited 1/1 🧪️tests/🧫️fixtures/💡️inferences/🎯️demand/🔣️.json
       "plan": ["storey", "wall-layout", "curtain-layout", "opening-frame", "room", "option-scope"]
lv0 RESET 1/1 ✏️editor/🗣️terminology/🎮️command-and-argument-labels/🦀️.rs
       empty_model: "No model yet: start with a ground floor, an example or a file", "Noch kein Modell: mit einem Erdgeschoss, einem Beis
lv0 edited 19/19 ✏️editor/🖥️play-app/🦀️.rs
       use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::{claim_backgrou
       if doc.render_operation().is_some() { shown } else { Demand::all() }
lv0 edited 1/39 ✏️editor/🧪️tests/🎯️demand/🦀️.rs
       use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{instance, Demand, ModelI
lv0 RESET 3/3 ✏️editor/🧪️tests/🔬️unit/🦀️.rs
       let key = world::SceneKey::of(committed, &config, selection, hover, framing, &preview, armed, false, None);
       world::pages_over(&snapshot, &inference, &config, selection, hover, framing, &preview, armed, false, None, Some(committed), meshes
lv1 edited 14/14 ✏️editor/🎮️commands/📤️export-model/🦀️.rs
       analysed_column: bool,
       Self { tool_id, owner, access: Default::default(), original_storeys: Default::default(), next_cold_column: 0, analysed_column: fal
lv1 RESET 9/9 ✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs
       fn a_file_of_a_state_nobody_holds_an_analysis_of_is_refused_in_words_and_other_failures_stay() {
       use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary};
lv2 edited 10/10 ✏️editor/🖥️play-app/🦀️.rs
       let held = semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(utility) || preview.running || semio_s_artifact_bim_model
       let config = if config.framed {
lv RESET 1/1 ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml
       "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🐚️shell/📦️packages/🦀️rust",
lv RESET 1/1 ✏️editor/🦀️.rs
       pub use semio_s_artifact_bim_model_shell::editor::bim::fault_notices::*;
lv RESET 1/1 ✏️editor/📋️manifest/🦀️.rs
       pub use semio_s_artifact_bim_model_shell::editor::bim::picks;
```

## Also missing in live, from other patches of the day
- `gestures-delete-lane.patch` (`✏️editor/🦀️.rs`, `✏️editor/🧪️tests/🔬️unit`)
- `host-input-new-document-bim-empty-birth-1223.patch` (the test of the empty model)
- `tree-window-revealed-1223.patch` and `-bim.patch` (`Interpreter/🟦️.tsx`, 6 lines); whether they had been applied to live before was not checked
- `1223e/0b-document-extent` (`📬️document-event-messages/🟦️.ts`), same reservation

Underlays and `bodies` were never in live, so their lines are not losses.

## Restore
Three-way: base `a`, ours live, theirs `b`; never copy a whole file over live, others have edited since. Older full states: `~/.frz/backup-1223/live-1223-0855.tar.gz` and `live-1223-1250.tar.gz`; shell TypeScript also in `~/.frz/planb*`.

## Guard
`.cache/bim-goal/guard.py` (copy of the one of the energy session) runs every two minutes, keeps every changed version of BIM, renderer elements, plugin module, ui elements, 2d and inference under `.cache/bim-goal/versions` and reports files that turn back to HEAD.
Check for lost lines: `python3 -I reverted-lines-1223.py` (paths of the window list are in its head).

## Exact versions before the reset (found 19:43)
The replica daemon wrote the resets and kept what it overwrote in `.cache/f/lost` (storage time 14:43 to 14:44; a few matches are older versions, see the time). Matched by content, copied to `.cache/bim-goal/kept-1443`: `before/` = the kept version; `plain/` = kept version, HEAD adds no line; `clean/` = three-way merge of HEAD and kept version without conflict (base: an earlier commit of that day); `conflict/` = the same with conflict markers. A clean merge is not proof of a right one. Nothing was written to live.

| Merge | Kept at | Lines only in kept | Lines only in HEAD | File |
| --- | --- | --- | --- | --- |
| clean | 12:57:00 | 1 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs` |
| clean | 12:57:05 | 1 | 1 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/📚️ifc4/🦀️.rs` |
| clean | 13:05:50 | 1 | 22 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs` |
| clean | 14:43:49 | 15 | 9 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪧️annotations/🦀️.rs` |
| clean | 14:43:49 | 5 | 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧬️data/🦀️.rs` |
| clean | 14:43:49 | 8 | 8 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🔋️energy/🦀️.rs` |
| clean | 14:43:50 | 3 | 3 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs` |
| clean | 14:43:51 | 10 | 10 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs` |
| clean | 14:43:51 | 11 | 8 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🔥️energy/🦀️.rs` |
| clean | 14:43:51 | 2 | 2 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/📤️first-export/🦀️.rs` |
| clean | 14:43:51 | 4 | 13 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🎮️command-and-argument-labels/🦀️.rs` |
| clean | 14:43:51 | 44 | 8 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs` |
| clean | 14:43:51 | 58 | 62 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` |
| clean | 14:43:54 | 1 | 1 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔬️unit/🦀️.rs` |
| clean | 14:43:54 | 1 | 1 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/🦀️.rs` |
| clean | 14:43:54 | 1 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📊️csv/🦀️.rs` |
| clean | 14:43:54 | 3 | 3 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/📚️ifc4/🧪️tests/🔬️unit/🦀️.rs` |
| clean | 14:43:54 | 66 | 2 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🌿️gbxml/🧪️tests/🔬️unit/🦀️.rs` |
| clean | 14:43:55 | 12 | 6 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🦀️.rs` |
| clean | 14:44:09 | 19 | 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts` |
| clean | 14:44:09 | 3 | 1 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx` |
| clean | 14:44:09 | 5 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` |
| clean | 14:44:10 | 3 | 2 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs` |
| clean | 14:44:10 | 5 | 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` |
| clean | 14:44:11 | 20 | 1 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📚️natural-source/🧪️tests/📚️file-actions.test.ts` |
| clean | 14:44:12 | 1 | 1 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts` |
| clean | 14:44:13 | 2 | 2 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/✏️rename/🟦️.tsx` |
| clean | 14:44:14 | 4 | 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql` |
| conflict | 14:43:49 | 5 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦴️structure/🦀️.rs` |
| conflict | 14:43:51 | 1 | 1 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🌿️gbxml.rs` |
| conflict | 14:43:51 | 15 | 7 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs` |
| conflict | 14:43:51 | 2 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️args-bridge/🦀️.rs` |
| conflict | 14:43:51 | 74 | 15 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` |
| conflict | 14:43:52 | 10 | 5 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️chrome/🦀️.rs` |
| conflict | 14:43:54 | 105 | 14 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🌿️gbxml/🦀️.rs` |
| conflict | 14:43:54 | 16 | 4 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧊️gltf/🦀️.rs` |
| conflict | 14:44:11 | 10 | 34 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx` |
| conflict | 14:44:11 | 11 | 5 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts` |
| conflict | 14:44:11 | 26 | 39 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts` |
| conflict | 14:44:12 | 1 | 1 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🔎️search/🎛️box/🟦️.tsx` |
| conflict | 14:44:12 | 1 | 11 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts` |
| conflict | 14:44:12 | 3 | 2 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🟦️.tsx` |
| conflict | 14:44:13 | 24 | 5 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts` |
| conflict | 14:44:13 | 3 | 3 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📬️artifact-opening/🟠️open-entries/🟦️.ts` |
| conflict | 14:44:13 | 4 | 3 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts` |
| conflict | 14:44:14 | 20 | 2 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx` |
| plain | 14:43:45 | 1 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml` |
| plain | 14:43:49 | 2 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` |
| plain | 14:43:54 | 2 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🏡️house/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` |
| plain | 14:44:09 | 14 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json` |
| plain | 14:44:09 | 16 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📐️geometry-values/🦀️.rs` |
| plain | 14:44:10 | 3 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs` |
| plain | 14:44:10 | 4 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx` |
| plain | 14:44:10 | 5 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📚️natural-source/🧫️fixtures/🔣️.json` |
| plain | 14:44:11 | 2 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts` |
| plain | 14:44:11 | 2 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts` |
| plain | 14:44:13 | 2 | 0 | `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/⚙️configuration/🟦️.ts` |
| plain | 14:44:14 | 7 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql` |
| plain | 14:44:14 | 7 | 0 | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto` |
