**live-next: free: the fleet session has its copy** (25 December 05:46)

## The build's copy (25 December, 06:02)

- **Digest:** 385c4ab43128ded3743a8ea7ee8b9166f953a3a41d5be2a8cf314078243dcc85. The view is closed (`freeze.md`) and has not changed since that copy. `live-tree/rehearsal-build.tsv` holds our files in it with their SHA-256: the landing list is made from these.
- **Tests:** the fleet runs the unit tests from its own folder `.cache/fleet-view-tests`, the view with seven refreshed plugin lock files (never landed).
- **Only in the view, not in live-next:** the limit laws (`limit-laws/apply.py`).
- **Only in live, not in the view:** forms' command `openFill`; the landing must not overwrite it.

## State on 25 December, 04:55

- **View:** complete, round view6 runs from the copy of 04:33 (digest 9b89d9f3…). Ten files changed since then, none of which affects compiling (`live-tree/view-changed-since-view6.txt`).
- **Freeze:** no foreign updates any more; only corrections for faults from view6.
- **View only, never landed:** the lock files of the raster, cad and trinity workspaces, aligned to the hub's versions for the unit tests (`align-test-locks.py`; raster also has rangemap 1.9.0 and cipher 0.5.2).
- **Held back from the view until after the build (coordinator, 25 December):** what live-next got at 05:16 or later, first the history preview in the store with its law and fixture key, and the export paging if it lands there. `view-late.py` takes only named paths now. The landing must take its texts from the view that was built, not from a newer live-next; check that before the list is made.
- **At the landing:** `live-tree/landing-theirs.tsv` (the author's text stays) and `live-tree/view-fixes.json` (our corrections on the author's text) belong to the list.
- **Import limits and unpacking:** `unbounded-inflate.md`.

# 🌳️ Live tree: coherence and compilation (state 2026-12-23 23:31)

## Verdict

**The live tree does not compile yet, as far as proven.** Eleven fleet checks of `semio-os-mcp` from live content failed. The last one (23:08 to 23:20) stopped at `semio-os-store-text-io`, whose missing import had reached live at 23:01, after the snapshot was copied. Round 12 is held (see below); from now on a round takes over what changed in live while it was prepared.

**The build copy (`.cache/native-mcp/src`) is a different source.** There, all 50 plugin packages of the wave pass `check` for wasm32-wasip2 (21:08). See the last section. That says nothing about live.

## Resume here

**State 2026-12-24 23:30.** `.cache/live-tree/view` is the source of the final build: live, the publications on their way, 935 unpublished files read from their authors, and our landing (869 files, none held back). It loads in all three workspaces; nothing is compiled. Made by `sh landing-all.sh`; before a new run read the authors' folders again with `origin-group.py`. Details: `landing-plan.md`, commands: `live-tree/view-commands.md`. Everything below is older.

**State 2026-12-24 08:00.** The hold is lifted. The work now happens only in `.cache/native-mcp/live-next`; nothing is written into the live tree and nothing is sent to other machines until the starting session calls the merge.

- **Source of truth** since 24 December 10:07 is `live-next` itself: the replica put older versions over live (see "Live against live-next").
- **Source.** `.cache/live-tree/base` = live of 07:46 (pure, 197,102 files; the base for the later three-way merge). `live-next` = that copy + 96 files whose newer published version is still queued in the replica here (`🗑️generated/live-tree/next-queued.txt`) + a `Cargo.lock` with two corrected dependency lists (`semio-os-mcp-shell-channel` to `semio-framework-async`; `semio-plugin-runtime-exchange` to `semio-framework-job-receiving` and `semio-framework-value-native-owned`). `node_modules`, `.git`, `.cache`, `.storybook` come from `gateway-src`.
- **Static checks.** Root, hub and framework workspaces resolve offline with `--locked`; no mounted file is missing outside tests; no wrong array length. Three test targets are missing (norm exactness, gismap load units, energy bestest). The shared fleet store still does not answer, so the journal index is that of 23 December.
- **Compile.** `bash "$T/next-round.sh" g1 gateway semio-hub-note-component` (detached, one build turn) waits in the build queue, since the starting session's answer with NATIVE_NEXT=0. Logs `🗑️generated/live-tree/next/g1-host.log`, `g1-guest.log`, end marks `g1.done`. **Nothing of live-next is compiled yet.**
- **Correction scripts** (now rehearsed by the gateway agent, table in `report-gateway.md`; what comes out at the merge is in `merge-state.md`). `--check` only: All of `final-source.sh` fit except `args-declare-more` (known: anchors moved in live) and `decode-batch/fix-work-demand` (to be tried again after `decode-batch`).
- **Next.** Gateway and note green; then the unit tests of note (`semio-s-artifact-note-note-unit-tests`, 26 errors on the frozen line, run c2 of the jobs agent), corrected in `live-next` if red; then the corrections; then the 50 components with the same script; then `check --tests` over the packages the corrections touch. The list of changes: `python3 "$T/next-diff.py" .cache/live-tree/base .cache/native-mcp/live-next`.

## Live against live-next (24 December 10:30)

`live-next` is the source of truth; it is never refreshed from live as a whole. Live differed from it in 1,066 files at 10:27 and 1,133 at 10:46. List with verdict, time and origin: `live-tree/live-verdict.tsv` (from `live-against-next.py`, then `live-verdict.py`; both only read).

| Group | Files | At the landing |
|---|---|---|
| Live lost our text: our unpublished edit overwritten (414), older published version (13), text in no journal (17), text this Mac itself published at 10:10 out of the old backlog (15) | **459** | write live-next's text |
| Our corrections in live-next only (`next-fixes/`, locks, queued files) | 8 | write live-next's text |
| Others published something newer | 603 at 10:46, rising | keep; three-way where our text differs from theirs |
| New files of others | 18 | keep |
| Deleted by their authors | 44 | leave deleted, unless a file of live-next still mounts them |

- The order comes from the journal (rebuilt 10:28); for texts that were never published, from the publication time against the time of the file at 07:46.
- Check against the copy of 09:46: of the 444 lost files 438 are in it with exactly the text of live-next, 3 differ (`next-fixes` corrections and the hub lock), 3 are not in it.
- Largest parts of what live lost: norm artifacts 259, `💻️os/🔨️modules` 64, fem 13, block 11.
- The list goes stale while the replica writes: run both scripts again right before the landing.

## Changes of other agents in live-next, for the landing

- Gateway agent: group 1 (`group1/changed-files.txt`) and turn-length (four files).
- Merge, store and jobs agents: rows in `plugin-errors.md`, lock files with `live-next-locks.py`.
- Editors agent: `🔌️plugin/📇️registry/📽️projection/🟦️.ts` (`generate --complete` refuses an incomplete catalog) and the law `📇️registry/🧪️tests/📇️complete-catalog/`; script `complete-catalog/apply.py`. TypeScript only.

The landing list is made from live-next against live, so all of these are in it.

## Note's unit tests without new downloads (24 December)

`align-lock.py` brought 65 external versions in note's own `Cargo.lock` (live-next) to those of the hub lock; `bitflags` stays at 2.13.2, which `lopdf` requires. `semio-s-artifact-note-note-unit-tests` then needs 342 external crates, all in the hub or the root lock. comrak, dxf, rangemap and lopdf are needed only by other tests of that workspace and are still the user's decision. The first version was refused at 15:34 on g1-m02: two local packages nobody uses, plus three faults of the script found afterwards (order of equal names, `chrono`, two entries only the hub switches on). The version of 15:39 equals what Cargo itself resolves here offline, except for comrak, dxf and lopdf and what they need, which empty stand-ins replaced in that comparison. Text before: `🗑️generated/live-tree/note-lock.before-align`.

## Edits of ours that were replaced before live-next was cloned (24 December 14:40)

`overwritten-before.py` compares the frozen copy with live-next: 125 files hold lines of ours there, never published, that a later published version does not have (`live-tree/overwritten.tsv`; trial merges in `🗑️generated/live-tree/overwritten/files` and `conflicts`). **These are candidates, not proven losses**: a part was replaced on purpose, by us or by the later version. Two cases are proven: `evaluation_args` in norm and the fem 2d editor, both corrected by now.

Largest candidates: fem 3d editor (49 lines), wfc grid3d host inferences (36), `🧵️instance/🔌️plugin-app-impl` (32), `🔲️pixels/🧩️compositing` (21), and 13 norm editors with the same 7 lines each (the call of `declare_item_edits`).

## Taken in at 14:27, and the landing as a dry run (24 December 14:33)

**Taken into live-next** (`stage-placed-1423.tsv`): 413 files of others, 1 deleted file out. remodel is complete now, with one file read from g1-m01 (`🔲️pixels/📤️png-encoding-core`, three functions added, nothing removed, never published). Also `🎚️mode/🦀️profile/🟦️.ts` from live. Root, hub and framework pass `--locked`. **Not compiled yet.** State: `live-next-1427.sha`.

**Still held back:** energy, bim, window-kits, reactor surfaces, tool-run, `🦑️repo`, three lowpoly files, the manifest of `semio-plugin-tests-05-4` (every published version lists a dependency twice). The parts of energy, bim and window-kits that are missing here exist on g1-m15, unpublished; I read 12 of them (`🗑️generated/live-tree/peer-read/g1-m15`).

**Dry run again, 15:09:** 636 files to write, 57 to merge without conflict, 9 by hand (architect 2, lowpoly 3, forms 1, deck exchange, hub manifest, one ShellHost schema), 302 to leave as they are in live, 182 lock files made again at the end. **bim is no longer held since 15:17:** its missing files were read from g1-m15 and the whole newer state is in live-next. At the landing its 9 unpublished files go into live too, which also gives the hub workspace the two bim crates it lacks. **Held groups at 15:07:** none of energy, bim, window-kits, reactor surfaces and tool-run is complete; `🦑️repo` is, and no build uses it. Note's unit tests go to the fleet; `next-note-tests.sh` is no longer queued here.

**Landing, dry run** (`landing-plan.py`, table `live-tree/landing-plan.tsv`): see the numbers in the table; `write` puts live-next's text into live, `keep` leaves a newer text of others, `merge` is a three-way merge without conflict, `hand` needs a decision, `lock` files are made again from the manifests at the end.

## Groups held back: what has become complete (24 December 13:20)

Tested with everything put in: manifests, mounted files and undefined names. **None of the groups the plugin build needs is complete.**

| Group | Files | Still missing |
|---|---|---|
| energy | 82 | five crates (window model and its gestures, window results, weather, gas), `🧵️gesture-reduce`, 52 test files |
| bim | 105 | two crates (gbXML xml, plan drawing), `🗐️type-copies`, 4 test files |
| remodel | 111 | 10 mounted source files (camera pose files, capture metadata, depth, three mesh repairs, frame payload parts, scene frame, frame priors), 27 test files |
| window-kits | 2 | `📈️chart` |
| reactor surfaces (g1-m15) | 2 | `ViewModel::copy_extent` |
| tool-run (g1-m01) | 6 | `ToolRunJobSlot` with three parameters |
| `🦑️repo` | 65 | nothing missing any more, but no build here uses it |

**New since 12:40 and complete:** 38 files to place, mostly wfc and os modules (9 more need nothing or have no base). They go in right before the next copy for the fleet.

## live-next, state of 24 December 12:41

**Afterwards 25 of the placed files were taken back out** (`next-take-back.py`): the two half-published groups, now in `next-held-groups.tsv`, and 17 old publications. `next-stage.py` no longer counts publications before 22 December 14:55. `undefined-names.py` finds names that placed files use and nothing defines; run it before every placing.

- **In it:** the clone with `next-fixes` (11 corrections), group 1 of the gateway agent (41 files), 837 newer files of others, 45 deleted files out. Root, hub and framework resolve offline with `--locked`. Gateway and note compile in the corrected state of 13:08.
- **Two states:** `🗑️generated/live-tree/live-next-1212.sha` (the copy g1-m18 compiles) and `live-next-1245.sha` (12:41); 876 files are changed or new between them. `live-next-1243.sha`, made later, adds turn-length (gateway agent, 12:42) and is the state the next round compiles.
- **Placed:** 493 files as published, 274 new ones, 61 where theirs already holds our edit, 8 merged without conflict (`Cargo.lock`, lowpoly manifest, cad editor scope and viewer, playbook editor, imperative editor and io, plugin render interaction), 1 solved by hand (dag model). Table: `live-tree/stage-placed-1240.tsv`. Three of the merged ones are also in group 1: playbook, imperative, lowpoly.
- **Still held back (362):** energy, bim, remodel, window-kits, `🦑️repo`; NodeGraph was complete by now and went in.
- **Corrected in others' files:** two dependencies listed twice in the manifest of `semio-plugin-tests-05-4` (published so by g1-m01); one lock entry in `🧰️framework/Cargo.lock`.
- **Without a base, left as ours:** `🏛️ShellHost/🪪️hub-actor/🧬️schema/🔣️.json` (g1-m07 published another text).

## New work of others, staged for live-next (24 December 10:57)

`next-stage.py` takes the newest version published by another machine from the journal, not from live, because this Mac's backlog also published old text of its own at 10:10 (fem). Nothing is written into live-next yet. Table: `live-tree/stage.tsv`; files: `🗑️generated/live-tree/stage/files`.

| Result | Files |
|---|---|
| Only they changed: theirs | 328, and 19 new ones |
| Both changed, theirs already holds our edit | 10 |
| Both changed, merged without conflict: cad editor scope, cad viewer, plugin render interaction | 3 |
| Conflict solved by hand: `🕸️dag/🗃️model/🦀️.rs` | 1 |
| Ours already has it | 1 |
| Deleted by their authors, no longer mounted: 44 of `🧊️3d`, 1 of `📚️course` | 45 |
| **Held back** | 344 |

- **Conflict, dag model:** the newer parent file (g1-m17) no longer mounts `🔷️silhouette`, which g1-m22 published on its own at 08:23 and which node rows, node facts and the drawing code use. The mount stays, their other change is taken.
- **Held back as whole groups** (`next-held-groups.tsv`), since their publishers have sent only a part: energy (five crates missing), bim (two crates missing), remodel (about 39 mounted files missing), NodeGraph and window-kits (one mounted file each), and `🦑️repo`, which no build here needs. live-next keeps its working state of them; at the landing live keeps theirs.
- **Static check of the result** (copy in `.cache/live-tree/view`): manifests complete, no missing file outside tests. Five test files are not published (wfc live-run and mounted-run, 2d regions benchmark, plugin open-extensions and tool-run-live-edits), so `check --tests` of those crates will fail. Root `Cargo.lock` needs two dependency lists (`semio-plugin-tests-07-3`, `-11-2`).
- **For the gateway agent**, staged files that tonight's clones also changed (`live-tree/stage-touches-scripts.tsv`): lowpoly manifest (a declaration script), kernel notice labels, kernel history and `📡️spr/🦀️.rs` (design B).
- **To put them in:** `journal-index.py`, `next-stage.py`, `stage-view.py` and the checks again, then `next-place.py --check`, `next-place.py`, then `live-lock.py . --fix`.

## Rounds of live-next (24 December)

| Round | Result | Correction (all in `next-fixes/changes.json`) |
|---|---|---|
| g1 gateway, 08:06 | `semio-os-mcp-guest-document-codec`: `hub_socket_reactor` moved to a crate that depends on it | uses the store's shared reactor directly |
| g1 note, 09:01 | `semio-s-artifact-note-note-mutations`: svg import mounted where `semio_hubs` is not | mounted in the `v1` crate, dependency on the semio document hub, locks of hub and note |
| g3 note, 09:29 | **`semio-hub-note-component` compiles** (`check`, wasm32-wasip2; not linked, no tests) | |
| g5 gateway, 09:54 | `semio-os-mcp-routing`: `same_members` missing, `same_history` private | the sync half of `head-reload-fix.py`, overwritten in live on 24 December 01:51 |
| **gateway on g1-m18, copy of 12:12** | **`semio-os-mcp` compiles**: exit 0, no errors, library and binary (`check`, default features; not linked, no test code) | log `.cache/f/remote-operations/day/gateway/cargo.log` |
| g6, g7 gateway here | never started, no memory | |
| gateway on g1-m02, note on g1-m07, state of 12:43 | both stop at `semio-plugin-plugin-program` (`ViewModel::copy_extent` nowhere defined) and `semio-plugin-instance-jobs` (`ToolRunJobSlot` with three parameters, the struct has one) | half-published changes of g1-m15 and g1-m01: 8 files back to the text before 12:40 |
| **gateway on g1-m02 and note on g1-m07, state `live-next-1320.sha` (copy of 13:08)** | **both compile, 0 errors**: `semio-os-mcp` 1,129 artifacts in a new build folder, `semio-hub-note-component` 1,102 (707 compiled, 395 reused); not linked, no test code; logs `gateway-3`, `note-3` in `.cache/f/remote-operations/day` | also 17 files back that were published on 20 December or earlier and never were part of a compiling state |

## Half-overwritten corrections (09:57)

`half-overwritten.py <tree>` runs a correction script dry (writes stay in memory) and shows what it would still change. Checked: the 23 scripts behind the rows of `merge-state.md` that say "in live: yes" or "partly", as far as a script exists.

- **live-next:** 22 whole. `runtime-succession/host.py` stops at an anchor that is also gone in `gateway-src`; the file is identical in both, so nothing was lost there, the script is just older than its result.
- **live itself:** `head-reload-fix.py` must be applied again (sync file). `host-awake` and `media-refusal` each lack one dependency entry in `Cargo.lock`; `live-next` has both. Everything else as in live-next.
- **Without a script, so not checked this way:** profile rows, guest input loop and decode-turns, `plugin_exports!` form, fault codes, Process3dMembers, view-verb gating. `lost-edits.py` covers their changes since 22 December 21:47 only where `gateway-src` has them; it found no loss.

**At the landing:** `landing-check.py <list.json>` compares the hashes of all landed files with live, right after writing and again 10 minutes later.

## Newer published files that are not in live yet (96, 24 December 07:46)

`live-next` has them, taken from the published version. Still queued in the replica here.

- 75 shell fixtures in `🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧫️fixtures/`: `↔️set-action-pane-expanded.json`, `↩️focus-after-closing-focused-window.json`, `⏏️unregister-loaded-plugin.json`, `⏮️reset-command-args.json`, `⚓️reset-dock.json`, `⚔️set-conflicts.json`, `⚖️select-conflict.json`, `✅️resolve-conflict.json`, `✏️set-active-tool.json`, `❔️error-resolve-unknown-conflict.json`, `❔️error-select-unknown-conflict.json`, `➖️error-set-panel-size-negative.json`, `🈳️error-set-window-title-empty-id.json`, `🌐️set-sync-backbone-uri.json`, `🌐️set-ui-locale.json`, `🌗️set-ui-appearance.json`, `🌳️set-tree-open-state.json`, `🎓️set-active-tutorial.json`, `🎨️set-ui-theme-id.json`, `🎭️set-open-with-focus-role.json`, `🎮️set-command-expanded.json`, `🎯️focus-window.json`, `🏁️complete-introduction-interaction.json`, `🏷️set-app-label-override.json`, `👁️set-panel-visible.json`, `👋️auto-start-introduction.json`, `👣️set-introduction-step.json`, `👤️set-active-session.json`, `👻️error-unregister-unknown-plugin.json`, `💡️set-document-inference-port.json`, `💧️hydrate-dock-ui.json`, `💬️open-dialog.json`, `💾️set-storage-scope.json`, `📏️set-panel-size.json`, `📝️set-ui-driver-draft.json`, `📥️stage-action-arg.json`, `📨️stage-command-arg.json`, `📱️set-mobile-panel-visible.json`, `📲️set-mobile-panel-path.json`, `🔋️set-plugin-status.json`, `🔌️register-loaded-plugin.json`, `🔍️set-search-open.json`, `🔎️set-find-open.json`, `🔑️panel-path-memory-keys-independent.json`, `🔔️show-transient-notice.json`, `🔕️dismiss-transient-notice.json`, `🔣️set-window-icon.json`, `🔤️set-window-title.json`, `🔬️set-active-utility.json`, `🕳️error-close-dialog-empty-stack.json`, `🖊️mode-tool-exclusion-tool-clears-utility.json`, `🖌️set-ui-theme-draft.json`, `🗂️set-sync-card-kind.json`, `🗃️set-shell-layout-stack.json`, `🗝️set-opening-preference.json`, `🚦️set-document-sync-status.json`, `🚨️set-session-error.json`, `🚪️close-dialog-top.json`, `🛠️set-dock-override.json`, `🛤️set-sync-draft-path.json`, `🤝️set-merge-policy.json`, `🥞️dialog-stacking-open-second.json`, `🧠️set-panel-path-memory.json`, `🧩️set-shell-layout.json`, `🧭️set-panel-path.json`, `🧰️mode-tool-exclusion-utility-clears-tool.json`, `🧹️clear-document-inference-port.json`, `🧽️reset-action-args.json`, `🩺️set-plugin-supervisor-state.json`, `🪆️dialog-stacking-close-top-keeps-rest.json`, `🪑️set-active-example.json`, `🪟️set-extra-windows.json`, `🪪️error-close-dialog-unknown-id.json`, `🪭️set-action-pane-folded.json`, `🫙️error-set-ui-theme-id-empty.json`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🟦️.ts`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🦀️.rs`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🧪️tests/🦀️.rs`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎞️pptx/🔖️ecma-376/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎞️pptx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎞️pptx/🔖️ecma-376/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎞️pptx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/📦️packages/🟦️typescript/🟦️.ts`
- `🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🟦️.ts`
- `🧰️framework/🔨️modules/⏯️tool-run/🧪️tests/🧫️fixtures/⚖️lifecycle-law.json`
- `🧰️framework/🔨️modules/⏯️tool-run/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/♿️accessibility-dispatch-and-focus/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🎞️tick/🎮️operations/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs`

## Compile rounds of `semio-os-mcp` (fleet, `cargo carried`)

Source of a round: live, from round 2 on plus the published files still queued here, clean merges and `fixes-manual.json` (`prepare-round.sh`).

| Round | Stopped at | State |
|---|---|---|
| 1, 17:19 | `semio-os-channel-archive`: undeclared crate `semio_framework_replication_ids` | manifest was still queued, in the snapshot since round 2 |
| 2, 17:30 | `HISTORY_NOTICE_LABELS` 14 against 16 entries | corrected in live |
| 3, 17:49 | `🚧️turn-verdict` file missing | 9 files of g1-m01, published 17:55 and in live (seen 21:41) |
| 4, 17:56 | `semio-framework-job`, 3 errors (injection names, `🏭️construction/🦀️.rs:95`) | corrected by their authors; `🏭️construction` arrives through the queue |
| 5, 18:07 | 6 `MutationLeaf` errors | fault of the snapshot: `📋️build-owners.json` was not copied |
| 6, 18:31 | `semio-os-store-replay`, `🧬️supersession/🦀️.rs:35`: a local name hid the parameter `refusal` | corrected in live, since replaced by its author's own version |
| 7, 21:29 | `semio-framework`: `history_digest` and `RunningIds` re-exported twice in `📦️packages/🦀️rust/🦀️.rs:13` | corrected in live: g1-m11's published text, which contains ours |
| 8, 21:51 | `semio-os-store-sync-folder`: append record names missing | fault of the snapshot: `merge-own.py` took a version that was no ancestor as merge base and dropped our append work. Script corrected, live was right |
| 9, 22:22 | `semio-framework-io-schema` and `semio-ui-scene-plane`: `🚪️io/🧭️route/🦀️.rs` and `🔤️text-overlay/📏️lines/🦀️.rs` missing | **missing in live itself**; g1-m17 and g1-m10 have them. `fill-mounts.sh` fetches such files into the snapshot |
| 10, 22:43 | `semio-os-io`: `semio_os_store_envelope`, `semio_framework_schema_composition` not declared | snapshot of 22:21 had g1-m17's code without its manifest of 22:14; live has both |
| 11, 23:08 | `semio-os-store-text-io`: `decode_document_pack_bytes` not imported | snapshot between two parts of g1-m17's change (22:45 and 23:01); live has both |

Open in live itself: the published files still queued here, and two gaps in `Cargo.lock` (`blob-port`; `plugin-instance-render` to `pack-json`).

## New files arrive later than the files that mount them (22:45)

`live-tree/missing-files.tsv` (made by `missing-files.py`) lists 124 mounted files that round 9 lacked: mounting file, journal entries of both, machines that have the target. All 64 that have since been published are in live. Of the 60 others, 58 are in no journal and 2 were deleted by g1-m21 while g1-m17 still mounts them. So the replica here writes what it gets; the publishers send changed files well before new ones. A few files that only the second and third pass uncovered are not in the list.

## Checked statically

| Check | Result | Tool |
|---|---|---|
| Cargo manifests (members, path dependencies and package names, workspace dependencies, features, targets) | 5,685 manifests, 295 workspaces, 0 findings (16:46) | `live-manifests.py` |
| Files behind `#[path]`, `include!`, `include_str!` in framework and hub | none missing in non-test code; the test files below are missing | `missing-mounts.py` |
| Newest published version against live | 645 older, 617 own content, 35 absent (14:50), falling while the replica catches up | `journal-index.py` |

## Changed in live

| Path (shortened) | Why |
|---|---|
| `🎠️kernel/📜️history`, `📦️packages/🦀️rust` | `history_head_edit_id` was called by the history view and MCP history but defined nowhere |
| `🧾️action-arg-definition` | `ActionArgDef::hidden()`, called by a test |
| `🌉️mcp/…/🔁️exchange-turns` | `read_child_heads` visible to `artifact_app_frames` |
| `ProgramBridge/…/🧳️wasm-program-exchange` | `gateway_exchange`, called by `handle-doors.rs:103` but not defined there |
| `Shell/…/⌨️keyboard:739` | palette chord uses `args_require_staged_form` like its siblings |

Five test files that were never published, restored byte for byte from their authors' machines with the read-only mesh verb `read` (`mesh-fetch.py`): hub `🛰️offline-peer-laws` (g1-m10), fem 3d `📥️geometry-import/🧪️tests` and `surface-source.json` (g1-m05), plugin `cadence.json` (g1-m07, same meaning as the g1-m05 version), wgpu `canvas-raster-transport.tsv` (g1-m06).

Per file decisions: `live-tree-framework.md`, `live-tree-renderer-hub.md`; open: `live-tree-plugins.md`, `live-tree-norm-stdio-wfc.md`.

## Still missing on every machine that answered (test code only in framework)

g1-m08, g1-m09 and g1-m19 did not answer. Full list: `🗑️generated/live-tree/mesh-fetch.log`.

- value: `♻️retirement/🔗️arc-custody/📦️original/🧪️tests`, `🧳️owned/🧳️original/🧪️tests/own-recovery.json`
- pack json `📄️string-token/🔣️.json`; dsl `🎟️work/🧪️tests/📥️bank` (two places)
- ui wgpu `📤️staging/🧪️tests` (3 files), `funded-scene-turn.tsv`; Scenes canvas2d (4 files)
- plugin `projection-birth.json` (g1-m22 published it 22 Dec 21:15 and deleted it 21:24)
- energy `🧰️leaf` (28 references), `🧰️law`, `🔗️root`; stdio ifc `🧪️laws-1` (3 files), dwg `🏷️written-dialect`

## `age_chunked_read` is called again (15:49)

An edit of ours that live had lost. The call now stands in `🔀️plugin-exchange` after both branches of a decoded command, so it runs once per dispatched command. The build copy has it inside the branch that editor commands (`Command`) skip, so there the commands that change the document do not age a held read: take live's place when syncing.

Law: `a_chunked_read_nobody_continues_ages_out_through_the_real_exchange` in `📦️document-archive-commands/🧪️tests/🪪️documentless`, fixture `🧫️fixtures/⌛️chunked-read-ageing/🔣️.json` (a quiet read, a continued read, editor commands). Parsed, not compiled, not run.

## Imports compared with the compiling copy (15:55)

`live-uses.py` lists undeclared crates and imported names that no reachable crate mentions; run on live and on the build copy, only the difference counts. For `semio-os-mcp` and the 596 crates below it the difference is empty. It does not check types, signatures or method names.

Gateway plus all crates of `crates-plugins.txt` (1,919 crates with everything below them, repeated 15:59): no real difference. The one hit, `OpQuality` in `semio-s-plugin-flow-brep`, is a false alarm: `📐️brep/📸️representation` re-exports the contract crate as `contract`, which defines it since 20 December; the script does not follow a re-exported crate. The same blind spot can hide a real error behind such a re-export. (Void: a first plugin comparison at 15:55 compared live with itself.)

## Live against the fleet (16:48)

Two different groups, which earlier numbers in this report and in my messages mixed:

1. **Waiting: 2,122 files** published in the last 30 hours that the replica here has not applied, 1,399 of them for 1 to 2 hours. Largest: remodel 582, os modules 388, `🧊️3d/📐️brep` 279, flow extensions 195, procedural 164, stdio 127. The queue grew from 1,065 (14:36) to 2,442 (16:46) while the status shows 0 applies: blocker g1-m14-487. Until they arrive, live is an older state of these areas than the fleet's.
2. **Different: 487 files** whose newest published version is older than 30 hours. din16798 (217) is on purpose: `report-D.md:636` restored the state from before a rollback of 17 December. en1998 (134) and the shell tests (75) were not traced one by one. The replica refuses restored texts as older versions, so they do not reach the fleet: **a worker checks din16798 in its rolled-back state, not in ours.**

Two groups that live already mounted while their files were still queued were placed by hash (`apply-group.py`): `🪞️config-followers` (4 files, g1-m18) and the crate `🫙️blob-port` (5 files, g1-m21). Without the second one no crate of the root workspace loads.

## How the checks run

`repo fleet run cargo check` never got a replica cut young enough (blocker g1-m14-179). `cargo carried` sends a folder instead and works. Workers used: g1-m13, m15, m21; g1-m02 stalled twice without compiler output, cause not proven.

## Tools

`prepare-round.sh <label>` builds the snapshot and sends the gateway; `round-errors.py <label>` lists its errors. `wave-check.py` runs the plugin wave, `wave-errors.py` and `wave-fresh.py` read its logs, `wave-watch.py` follows requests that already run. `fleet-sweep.py` is superseded. `copy-only.py` and `copy-edit.py` compare the build copy with live by origin.

## Off limits: the head record work of the store agent (starting session)

Unfinished on purpose, parse-checked only. Never restore an older version; send compile errors as text to the starting session.

- `💻️os/🔨️modules/📡️spr/📜️history`: REC_HEAD 0x46, `encode_history_sealed`, `HistoryAppender::append_head`, `history_head`, schema `📇️head`, fixture `📇️head-record`
- `🧰️framework/🔨️modules/📡️replication` (format): `SprWriter::pending_chain_hash`
- the `🔁️fold` files of both modules; soon `🏪️store` (write on save, read on open)

## Off limits: new work of the starting session in live since 21:40

Not compiled as part of live. If a round stops here, send the errors to the starting session and correct nothing.

- actor succession: `🎭️actor/🎟️retained-turn/🎟️context`, `⚛️reactor/🎟️context/🌉️call` (checked in the build copy); its host part (wake, policy, operation, poll session, exchange-turns) is unchecked
- job ledger `semio-framework-job-return-budget`, batching of the maintenance job (`runtime-batch`): unchecked
- store: `same_history`/`same_members` in the folder sync, routing-and-shell-routed, head after load, load line (documents-and-backbone): unchecked
- interpreter: refusal reason (`call/🧮️unit`), sampler rows, profile constraints with a `trial` section
- fem draw-solid with new laws: checked in the build copy

## FEM: state of 15:20 to 15:50, superseded

**Later:** the reduced files did not compile either (✏️draw-solid). A separate agent of the starting session corrected fem in the build copy; its check there passed at 20:47 (reported by the starting session). Whether that correction is in live is not checked.

### Cause and owner

Live, like the commit, holds the callers of the 3D adaptive and ToolRun analysis but not their definitions:

| Missing | Used at (below `🏗️fem/🗿️artifacts`) |
|---|---|
| `semio_s_fem_mesh::MeshBuild`, `MeshBuildStage` | `🧊️3d/…/🧵️session/🦀️.rs:9-10`, `🎞️visual-job/🦀️.rs:15-16`, `surface-mesh.rs:374` |
| public `World3dSnapshotStore`, two-argument `world3d_snapshot_begin` | `🧵️session/🦀️.rs:50`, `🎞️visual-job/🦀️.rs:54`, `📄️page-job/🦀️.rs:112,210,539,590,641` |
| `linked_window_transient` | `🧊️3d/…/🖥️play-app/🦀️.rs:765`, `◻️2d/…/🎛️play-app-editor/🦀️.rs:798` |

**Owner: g1-m05**, whose replica has published nothing since about 18 December. `report-F.md` says these names were "never defined anywhere"; the mesh types and the public store do exist there (read-only comparison, `peer-tree.py`, `peer-own.py`, `peer-merge.py`). They belong to an unpublished development line in the fem and scene folders, about 1,600 files with content that is in no commit and no published version:

- trial merge outside live: 1,042 files apply, 163 new, 15 merge, 394 conflict (618 hunks)
- it changes the persisted snapshot (`footprintVertexIds`, `analysis`, `mesh`) and makes the 3D snapshot store an explicit argument, so `♾️infinite/🌍️world` has to change with it
- `linked_window_transient` was not found in the folders read

Not brought into live: it is another machine's unfinished work with a schema change.

**Decided by the starting session (15:45): live takes the reduced files of the build copy.** Done 15:50: seven files replaced (`🧵️session`, `🎞️visual-job`, `📄️page-job`, `🚀️session-api`, `🔌️json-io-and-arg-helpers`, both play apps). `📸️snapshot-preflight` keeps live's text, which already has the `case.id` fix. The replaced texts with paths and sha256 are in `fem-g1-m05-line/`. The other `.rs` and `.toml` files below both fem folders were identical in live and copy.

**Missing in FEM until g1-m05 publishes its line** (blocker g1-m14-581):

1. 3D surface export frames
2. the analysis ToolRun entry (2D and 3D)
3. 3D geometry import
4. the per-solid quality report

The 3D session unit tests still name parts of the full line, so FEM's test build stays red; its library build is what this change is for. Not compiled yet.

## Plugins, norm, stdio, wfc

- bim: `🪜️copy-elements-to-storeys` (6 files) restored from g1-m15; its missing mount broke the non-test build of `…-bim-model-mut-any-179`.
- energy: 31 test files point to the moved helpers. stdio ifc `🧪️laws-1` (5 paths) and dwg export test (1 path) corrected.
- iso16757: three editor files no longer call framework methods that do not exist; `📤️step-output/📬️publication.rs` is unmounted, not deleted.
- So energy and stdio no longer belong to the list of missing files above.

## Plugin wave from the build copy (wasm32-wasip2, `check --lib`, prototype)

All 50 pass (21:08), no known error. 49 were checked here, fem by its own agent. "Pass" means the package's component crate was compiled by `check`; it is not a linked component and no test ran.

- **Pass:** sourcing, draw, norm-eurocode, stdio-bim, space, layout, stdio-binary, playbook-module-procedural, process, stdio-media, stdio-image, stdio-cad, vcs, stdio-mesh, lowpoly, demonstrator, block, puzzle, cad, remodel, energy, raster, wfc, playbook, norm-eurocode-structural, flow, forms, bim, gis, architect, trinity, imperative, procedural, fem (by its own agent), norm, writer, mathematical, reasoning, sequence, dag, note, animate (g1-m13), stdio-semio, norm-energy, stdio-text, stdio-office, stdio-pdf, shooting, stdio, norm-eurocode-materials (g1-m15)
- The results come from two sources, `f0aac02c6ee0…` (18:32) and `a1daa1b871d3…` (20:01), which differ in 8 files (process, locks, Note descriptor); `process`, `sourcing` and note were checked with the later one.
- `process` failed at 19:21 (the hub used `SemioMembers` instead of `Process3dMembers`) and passed after the correction at 20:09.
- Still to do at the end: `fem` and `process` from the final frozen source of set 2.

## Landing dry run of 24 December, 18:43

Table: `live-tree/landing-plan.tsv`. Nothing was written into the live tree.

| Files | What happens |
|---|---|
| 785 | written |
| 65 | merged automatically |
| 31 | by hand: forms 9, lowpoly 4, architect 3, gis 3, remodel 2, one each in process, playbook, shooting, stdio, `🌎️hub/Cargo.toml` and five framework files |
| 412 | stay as they are, others have newer text |
| 181 | lock files, made again afterwards |

**The replica of this Mac is the bottleneck.** About 835 of the 881 files to write, merge or resolve hold text the fleet has never seen, so the replica has to publish them. Since 11:00 CET it published 9 to 38 files an hour (535 in its one good hour, 10:00 to 11:00); a pass takes 3 to 5 minutes. At that rate the landing would take one to four days. 839 files of others, the oldest from 17:49, have not arrived in live here either. Blocker g1-m18-656, confirmed for g1-m14.

Still held (`next-held-groups.tsv`): `🦑️repo`; g1-m01's tool-run change (plugin, puzzle, two test files); the reactor surfaces (`copy_extent`); three lowpoly files; the manifest of `tests-05-4`. Energy and the window kits (chart) are in.

**The numbers of 18:43 are replaced by `landing-plan.md` (dry run of 19:01):** the earlier dry run would have written over 17 newer files of others.

## Copy of the view of 25 December 06:02: all Rust results, but NOT the digest for the build (fleet session, 06:23)

**Do not build from this digest.** The view was opened again for TypeScript (`📇️registry/🎮️playground/🧭️session/🟦️.ts`), and one more correction may follow. The live-tree session says when the view is final; the digest for the build is entered here after that. The Rust results below stay valid as long as only TypeScript changes.

Digest: `385c4ab43128ded3743a8ea7ee8b9166f953a3a41d5be2a8cf314078243dcc85`. Files written in `.cache/live-tree/view` from the copy to 06:14: 0. It replaces the candidate `3449e0e3…` of 04:59; 16 files lie between them (`live-tree/view-closing-files.txt`).

| Part | Result | Last checked from |
|---|---|---|
| Gateway, first group, 22 crates with test code | green | this copy |
| Gateway, second group, 19 crates with test code | green | this copy (8); 11 reused, unchanged since `9b89d9f3…` |
| `semio-hub-lowpoly` and `semio-hub-stdio-binary`, library and component; stdio's zip and deflate, 4 crates | green | this copy |
| 31 further plugin components with stdio's ZIP, DWG, one tiled map crate | green | `3449e0e3…` |
| 16 plugin components without stdio's ZIP, 3 surface crates | green | `9b89d9f3…` |
| `limits-lowpoly`, 5 import limit laws | passed | this copy |
| `limits-stdio`, 2 laws against unbounded unpacking | passed (06:17) | this copy |

- What is not checked from this copy does not depend on the files that changed: by the lock files, no plugin component depends on a gateway crate; of zip and deflate only test files changed; lowpoly's artifact root reaches only its own component.
- Not yet checked in any round: `semio-hub`, `semio-hub-auth-client`, `semio-hub-hostile-input-laws`, `semio-s-artifact-gis-gismap-mcp` (they use the gateway; request `view8-hub` is out).
- "Green" means checked by the compiler in shared build folders. No component has been linked yet. The final proof is the build from this copy in empty folders.
- Any later change to the view makes this digest invalid for the build.
