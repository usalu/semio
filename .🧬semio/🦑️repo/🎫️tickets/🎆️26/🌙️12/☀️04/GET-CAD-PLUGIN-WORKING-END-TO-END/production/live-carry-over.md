# Carry-over of the applied guest patches into the live tree

## 1. Audit (25.12., before any change)

Method: the frozen base was rebuilt by reverse-applying the applied patches to `~/.sbc/s`; every hunk was then looked up in live. `CAD/` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/`, `OS/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`.

Hunks: 225. In live 60, missing 149, conflict 15, superseded 1. Also missing: the hand line `.keybinding("escape", "engagementAbort")`.

| patch | file | in live | missing | conflict / other |
|---|---|---|---|---|
| 01 | `OS/🔌️plugin/🪟️window/🦀️.rs` | #1 #2 |  |  |
| 01 | `CAD/✏️editor/🎭️modes/✏️edit/🦀️.rs` | #1 #2 #3 #4 #5 #6 #7 #8 #9 #10 #11 #12 |  |  |
| 01 | `CAD/✏️editor/🦀️.rs` | #1 |  |  |
| 01 | `CAD/🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs` | #1 #2 #3 |  |  |
| 01 | `CAD/👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs` | #1 |  |  |
| 01 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` | #1 |  |  |
| 01 | `CAD/✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs` | #1 |  |  |
| 01 | `CAD/✏️editor/🧪️tests/🔬️unit/👁️view-model/🦀️.rs` | #1 |  |  |
| 01 | `CAD/✏️editor/🧪️tests/🔬️unit/🧠️caches-and-faults/🦀️.rs` | #1 |  |  |
| 03 | `OS/🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority/🦀️.rs` |  |  | #1 conflict C1 |
| 03 | `OS/🏪️store/📦️codec/🧬️owned-schema/🦀️.rs` |  |  | #1 conflict C1 |
| 03 | `OS/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` |  |  | #1 conflict C1 |
| 03 | `OS/🔌️plugin/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs` |  |  | #1 conflict C1; #2 conflict C1 |
| 03 | `OS/🔌️plugin/🏛️ownership/🦀️.rs` |  |  | #1 conflict C1 |
| 03 | `OS/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs` |  |  | #1 conflict C1 |
| 03 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🦀️.rs` |  |  | #1 conflict C1 |
| 04 | `OS/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs` | #1 |  |  |
| 04 | `OS/🏪️store/🧩️composition/🚪️open/📜️history/🗂️dictionary/🦀️.rs` | #1 |  |  |
| 05 | `OS/🏪️store/🧩️composition/🚪️open/📜️history/🗂️dictionary/🦀️.rs` |  |  | #1 conflict C1; #2 conflict C1 |
| 05 | `OS/🏪️store/🧩️composition/🚪️open/📜️history/🗂️dictionary/🧾️record/🦀️.rs` |  |  | #1 conflict C1 |
| 05 | `OS/🏪️store/🧩️composition/🚪️open/📜️history/🗂️dictionary/📇️index/🦀️.rs` |  |  | #1 conflict C1; #2 conflict C1 |
| 05 | `OS/📡️spr/📜️history/🛂️identity/🪪️id/🦀️.rs` |  |  | #1 conflict C1 |
| 05 | `OS/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs` |  |  | #1 conflict C1 |
| 06 | `OS/🔌️plugin/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs` |  | #1 #2 |  |
| 06 | `OS/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs` | #1 #2 #3 #4 |  |  |
| 08 | `OS/🔌️plugin/🪜️maintenance-ladder/🦀️.rs` | #1 |  |  |
| 09 | `OS/🔌️plugin/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs` | #1 |  |  |
| 09 | `OS/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs` | #1 |  |  |
| 10 | `OS/🌿️vcs/🗃️history-ledger/🦀️.rs` | #1 #2 |  |  |
| 10 | `OS/🔌️plugin/🏛️ownership/🦀️.rs` | #1 |  |  |
| 10 | `OS/🔌️plugin/🪜️maintenance-ladder/🦀️.rs` | #1 #2 #3 |  |  |
| 11 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` | #1 |  |  |
| 11 | `CAD/✏️editor/🧭️app-manifest/🦀️.rs` | #1 |  |  |
| 11 | `CAD/✏️editor/🧰️kit/🦀️.rs` | #1 |  |  |
| 11 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | #1 |  |  |
| 11 | `OS/🏪️store/🧩️composition/📬️publication/🤝️group/🦀️.rs` | #1 |  |  |
| 11 | `OS/🔌️plugin/🧩️composition/📬️publication/🤝️group/📦️owner/🦀️.rs` | #1 |  |  |
| 13 | `CAD/✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/📦️packages/🦀️rust/Cargo.toml` | #1 #2 |  |  |
| 13 | `CAD/✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs` | #1 #3 #4 | #2 |  |
| 13 | `CAD/✏️editor/🧰️kit/📋️clipboard/🦀️.rs` | #1 #2 #3 |  |  |
| 13 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | #1 |  |  |
| 14 | `CAD/🧬️schema/🧬️mutations/🖍️replace-annotation/🧬️schema/🔣️.json` | #1 |  |  |
| 14 | `CAD/🧬️schema/🧬️mutations/🗒️create-annotation/🧬️schema/🔣️.json` | #1 |  |  |
| 14 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  |  | #1 superseded Escape part, taken out of 14 |
| 15 | `CAD/✏️editor/⌨️command-from-action/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/🎭️modes/✏️edit/🗂️catalogue/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/🎮️commands/🧱️object/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 15 | `CAD/✏️editor/📋️clipboard-job/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/📌️panels/🔍️inspection/🦀️.rs` |  | #1 #2 #3 #4 #5 |  |
| 15 | `CAD/✏️editor/📌️panels/🗿️artifact/🦀️.rs` |  | #1 #2 |  |
| 15 | `CAD/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs` |  | #1 #2 |  |
| 15 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/🦀️.rs` |  | #1 #2 #3 |  |
| 15 | `CAD/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs` |  | #1 #2 |  |
| 15 | `CAD/✏️editor/🧪️tests/🧷️prelude/🦀️.rs` |  | #1 |  |
| 15 | `CAD/✏️editor/🧭️app-manifest/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 15 | `CAD/✏️editor/🧵️retained-command-tools/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 15 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 15 | `CAD/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json` |  | #1 #2 #3 #4 |  |
| 15 | `OS/🔌️plugin/🦀️.rs` |  | #1 |  |
| 17 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` |  | #1 |  |
| 17 | `OS/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` |  | #1 |  |
| 18 | `CAD/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs` |  | #1 |  |
| 18 | `CAD/✏️editor/🧪️tests/🔬️unit/🧬️geometry-media-and-owners/🦀️.rs` |  | #1 |  |
| 18 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 |  |
| 18 | `CAD/🚪️io/🗺️spatial/🎬️producer/🧪️tests/🦀️.rs` |  | #1 |  |
| 19 | `CAD/🚪️io/🗺️spatial/🎬️producer/🦀️.rs` |  | #1 #2 |  |
| 19 | `CAD/🚪️io/🗺️spatial/🎬️producer/🧪️tests/🦀️.rs` |  | #1 |  |
| 20 | `OS/🔌️plugin/🧵️instance/🪆️children/📥️staging/📨️dispatch/🦀️.rs` |  | #1 #2 #3 |  |
| 21 | `CAD/🧬️schema/🧬️mutations/🗒️create-annotation/🧬️schema/🔣️.json` | #1 |  |  |
| 21 | `CAD/🧬️schema/🧬️mutations/🖍️replace-annotation/🧬️schema/🔣️.json` | #1 |  |  |
| 22 | `CAD/✏️editor/🎮️commands/🧱️object/🦀️.rs` |  | #1 #2 |  |
| 22 | `OS/🔌️plugin/📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs` |  | #1 #2 |  |
| 23 | `🧰️framework/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs` |  | #1 |  |
| 23 | `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs` |  | #1 #2 |  |
| 23 | `🧰️framework/🔨️modules/🕹️interaction/🦀️.rs` |  | #1 |  |
| 23 | `🧰️framework/🔨️modules/🕹️interaction/🧪️tests/🧫️fixtures/🫂️closed-groups.json` | #1 |  |  |
| 23 | `🧰️framework/🔨️modules/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` |  | #1 |  |
| 23 | `🧰️framework/🔨️modules/🕹️interaction/🧪️tests/🎯️set-laws/🟦️.ts` | #1 |  |  |
| 23 | `🧰️framework/🔨️modules/🕹️interaction/🟦️.ts` | #1 |  |  |
| 23 | `OS/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` |  | #1 #2 |  |
| 23 | `OS/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` |  | #1 |  |
| 23 | `OS/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` |  | #1 |  |
| 23 | `OS/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` |  | #1 |  |
| 23 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 #2 |  |
| 23 | `CAD/✏️editor/🧰️kit/🦀️.rs` |  | #1 |  |
| 23 | `CAD/✏️editor/🎮️commands/🔄️transform/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 25 | `OS/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` |  | #1 |  |
| 25 | `OS/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 25 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` |  | #1 |  |
| 26 | `OS/🔌️plugin/🧵️instance/🪆️children/📥️staging/📨️dispatch/🦀️.rs` |  | #1 #2 #3 |  |
| 26 | `OS/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` |  | #1 |  |
| 27 | `CAD/✏️editor/⌨️command-from-action/🦀️.rs` |  | #1 #2 #3 |  |
| 27 | `CAD/✏️editor/🧰️kit/📋️clipboard/🦀️.rs` |  | #1 #2 #3 #4 #5 #6 |  |
| 27 | `CAD/✏️editor/🎮️commands/🧱️object/🦀️.rs` |  | #1 #2 |  |
| 27 | `CAD/✏️editor/🎮️commands/📥️io/🦀️.rs` |  | #1 |  |
| 27 | `CAD/✏️editor/🧵️retained-command-tools/🦀️.rs` |  | #1 |  |
| 27 | `CAD/✏️editor/⚙️engine/🕹️interaction/🧲️scene/🦀️.rs` |  | #1 #2 |  |
| 27 | `CAD/🚪️io/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 27 | `CAD/🚪️io/📥️import-objects/🦀️.rs` |  | #1 #2 |  |
| 27 | `CAD/🚪️io/🛡️import-admission/🦀️.rs` |  | #1 #2 #3 |  |
| 27 | `CAD/✏️editor/🧰️kit/🦀️.rs` |  | #1 #2 |  |
| 27 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 |  |
| 27 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` |  | #1 #2 |  |
| 27 | `CAD/✏️editor/📦️packages/🦀️rust/Cargo.toml` |  | #1 #2 #3 |  |
| 28 | `OS/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` |  | #1 |  |
| 28 | `OS/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` |  | #1 |  |
| 28 | `OS/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` |  | #1 |  |
| 28 | `OS/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` |  | #1 #2 |  |
| 28 | `OS/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs` |  | #1 |  |
| 28 | `OS/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` |  | #1 |  |
| 28 | `CAD/✏️editor/🧰️kit/🦀️.rs` |  | #1 |  |
| 28 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 #2 |  |
| 28 | `CAD/✏️editor/🎮️commands/🧱️object/🦀️.rs` |  | #1 #2 #3 #4 #5 |  |
| 28 | `CAD/✏️editor/🎮️commands/🔄️transform/🦀️.rs` |  | #1 #2 #3 #4 |  |
| 29 | `OS/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` |  | #1 |  |
| 29 | `OS/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` |  | #1 |  |
| 29 | `OS/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` |  | #1 |  |
| 29 | `OS/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` |  | #1 #2 |  |
| 29 | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️flow-play-app/🦀️.rs` |  | #1 |  |
| 29 | `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` |  | #1 |  |
| 29 | `CAD/✏️editor/🧰️kit/🦀️.rs` |  | #1 |  |
| 29 | `CAD/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` |  | #1 #2 |  |
| 29 | `CAD/✏️editor/📣️fault-notices/🦀️.rs` |  | #1 |  |

16 is counted as 20 (its final state).

### Conflicts (live left as it is)

C1, patches 03 and 05 (member envelope and the history dictionary sized for it). Live has a newer design with its own bound:

| | live | patch |
|---|---|---|
| member bound | `DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES = 1_048_576` (the page mirrors it in `saved-state/document-size`) | `ARTIFACT_MEMBER_ENVELOPE_MAXIMUM_BYTES = 64 MiB` |
| semio member history | `HistoryReadLimits::DOCUMENT`, allocation `2 * DOCUMENT_ARCHIVE_MAXIMUM_BYTES` | frame 64 MiB, 1,000,000 records, 128 MiB |
| dictionary | 8,192 entries, 1 MiB; frame bound = verified end | 131,072 entries, 16 MiB, 2,048 index pages; frame 64 MiB |

The hunks of 03 that only use the new constant (replacement admission, hydration grant, close release grant) are left out with it. To check in live: the replacement admission still bounds a member birth by the 262,144-byte `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` while the archive accepts members of 1 MiB.

## 2. Page (`~/.sbc/w` against live)

Method: files where `~/.sbc/w` differs from `~/.sbc/s` in a line that live does not hold, then a look at each.

| what | live | verdict |
|---|---|---|
| nudge burst, member pick, marquee answer, panel tab (World3dHost, ShellHost) | in live | carried |
| tests `🚦️input-order/nudge.test.ts`, `member-pick.test.ts`, `panel-tab.test.ts` | absent | missing |
| `claimLocalAuthorV1` (undo after a reload) and `history-after-reload.test.ts` | `🪪️shell-session` (`openShellSessionV1`) with its own tests | newer design |
| `DocumentSizeWatchV1`, `documentFullnessV1` and `document-size.test.ts` | `saved-state/document-size` with `archiveExcessV1`, its own tests | newer design |
| `nextArchivePollTurnV1(advanced)` (`app-channel/archive-load-host`) | `unthrottledPause(32)` | newer design; live has no fast path after an advance |
| `world3dHitBehindSurface` (World3dHost instance node) | replaced by `world3dComponentOccluded` | newer design, but live's `section-and-edges.test.ts` (registered) still imports `world3dHitBehindSurface`, which no file exports: that law fails |
| CAD interaction prompts, annotation and construction-plane schemas, hub component descriptor | live is newer than `w`, or generated | no page fix |

## 3. What was carried over (25.12.; nothing compiled, nothing run)

- All patches listed as applied except 03 and 05 (conflict C1), and 30, including its 32 deleted files and its `Cargo.lock` hunk. From 06 the two replacement-admission hunks. 40 and `rejected-*` not.
- Hunks of section 1 after the carry-over: all in live except those of 03 and 05. 04 is in live in other words; where 30 rewrote lines of 27 and 29, 30's state is in.
- The Escape keybinding.
- New file `✏️editor/📋️clipboard-job`, laws of the patches, and the corrected tests of `~/.sbct/s` for CAD.
- Page tests `nudge`, `member-pick`, `panel-tab` (new files). They are not listed in `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (configs were not to be edited), so they do not run yet; each needs one `resolve(…)` line beside the other `🚦️input-order` ones.
- Law `a_session_of_five_hundred_boxes_reopens_whole` (backbone-commits, ignored like its 150 and 300 siblings).
- Left out: the debug print `retained_byte_sites_text` in two laws; in `artifact-app-laws` the test tree's `settle_registered_typed_operation` with a cap of 400,000 turns and a debug print. If `select_all_of_many_objects_is_bounded` or a many-object law stops on the turn cap, that is the reason.

## 4. Member envelope: does live's 1 MiB design solve what 03 to 05 solved?

**Not shown. No law that runs in live shows that a document with more than about 205 edits stays editable, or that 500 edits reopen.**

| question | finding | how seen |
|---|---|---|
| archive admission | 1 MiB; at the measured ~1.27 KB per box in one pane member (320,518 B at 250, 510,485 B at 400) 500 boxes are about 640 KB, the bound bites near 800 | arithmetic on a6d's measurement |
| beyond ~800 boxes in one pane | the page refuses to save it as too large (`SAVED_MEMBER_MAXIMUM_BYTES_V1`) | read |
| member drive | `member_ingress_release_bytes` and `open_birth_demand().capacity_bytes` are still refused above 262,144 B; 03 had raised both. Whether they grow with the member's size was not traced | read |
| hydration fold grant, close release grant | still derived from the 262,144 B decode bound; 03 had raised both | read |
| dictionary | 8,192 entries, 1 MiB per member history; at 1 to 4 new strings per edit this is 2,000 to 8,000 edits | read, strings per edit not measured |
| laws | `folder-reload-route` only shows that a member above 1 MiB is refused. CAD `a_long_session_reopens_whole` (150, 300, now 500) and `one_commit_creates_five_hundred_twelve_objects` would show it, but all are `#[ignore]`: the native settle loop stops first | read |

Our law is therefore in live, but ignored. To answer the question: run `a_session_of_five_hundred_boxes_reopens_whole` with `--ignored` once the load loop no longer stalls, or `long-session-run.mjs <url> 500 500` in the browser against a guest built from live.

## 5. Not checked

- No compile, no test run, no `rustfmt` (not installed for the pinned toolchain).
- `cargo metadata --locked --offline` on the CAD workspace stops with "cannot update the lock file": `Cargo.lock` needs an update (cargo does it on the first check). Whether it was already stale before the carry-over is not known.
- The hub descriptor `🌎️hub/🧩️compositions/📐️cad/🧩️component/🔣️.json` is generated; after 15 it should list `translate/rotate/scaleSelection` as actions. Regenerate it with the next guest.
- Found on the page, not changed: `section-and-edges.test.ts` imports `world3dHitBehindSurface`, which live no longer exports (replaced by `world3dComponentOccluded`).

## 6. Second carry-over (25.12. evening): 33, 43, 44

Applied to the live tree with `patch -p1` in that order, every hunk at its place (no offset, fuzz or reject; 44 applies only after 43). 33 includes the CAD `Cargo.lock` hunk, the new module `🎮️commands/📥️io/🗺️modelspace`, its law `🧪️tests/🗺️document-copy` and fixtures. Nothing compiled, nothing run in live. 40, 35, 36, 38, 39 are not carried. The `*.orig` files `git status` shows under `🧰️framework` are older than this step.
