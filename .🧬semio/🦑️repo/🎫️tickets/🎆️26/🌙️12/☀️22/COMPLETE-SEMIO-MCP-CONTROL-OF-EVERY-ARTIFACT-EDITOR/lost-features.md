# 🕳️ Lost features: our work that live-next does not have

## Store agent: every set 2 and second-build step against live-next (24 December, about 19:20)

Each script run on a throwaway clone of live-next inside a sandbox that denies writes elsewhere (`set2-audit/audit.py`, results `result*.txt`, diffs under `🗑️generated/set2-audit/`), plus a comparison of declared names with gateway-src/final-src (`names.py`). Nothing compiled. `in` = the step changes nothing or only rewrites identical or older text.

| Step | State in live-next | Side | Note |
|---|---|---|---|
| 1 sync-mcp | not judged here | host | copies whole gateway files; its names are all there. File-by-file comparison is the name audit's job |
| 2 runtime-guard | in (newer form) | host | first judged missing: wrong, the script did not recognise the newer `shortened_document` (see the runtime agent's section) |
| 3 runtime-lifetime | replaced on purpose | host | per-command renewal is out (`no-renew-apply`); the script's other anchors no longer fit |
| 4 runtime-refusal | in | guest | |
| 5 load-units-run | in (newer text) | guest | |
| 6 head-apply | in (newer text) | both | no declaration it adds is absent |
| 6b records-apply | in (applied today) | guest | was missing |
| 7 storage-apply | in as far as names tell | host | anchor no longer fits, text changed |
| 8 targets | in (guest half applied today) | both | guest half was missing |
| 9 action-address | in | guest | |
| 10 job-handle | in as far as names tell | host | anchor no longer fits; all 28 names present |
| 11 pin-release / pin-all | in as far as names tell | guest | anchors no longer fit |
| 11b history-lines | in | test | |
| 12 byte-payloads | in (newer encoder) | both | |
| 13 tree-walk | in | guest | |
| 13b preview-refusal | in (applied today, 18:50) | guest | `plugin-app-impl` lacks `retire_refused_preview`, the command custody manifest and the preview routes carry the older refusal handling. Required by set 2 |
| 14 channel-27 | in | both | |
| x admission-reason, succession guest, process-members, fem-draw-solid, head-on-load(+laws), reload-trace, outside-members, sessions | in | | sessions guest half applied today, was missing |
| x succession host | in as far as names tell | host | anchor no longer fits |
| x no-renew, load-stall, head-reload-fix | in | host | |
| B decode-batch | **MISSING** | guest | `history_decode_batch` and its laws absent; re-checked in the ladder's `DecodeParent` arm after the false alarm on step 2: no batching in any other form |
| B decode-work-demand | missing with decode-batch | guest | |
| B load-trace | out on purpose | guest | diagnostic |
| B small-error | out on purpose | guest | set aside (2,976 uncounted bytes) |
| B load-fix | no script exists | | |
| B runtime-ledger, runtime-batch, combine-ids, args-declare (1 unplaced: bim duplicateSelection), camera-args, args-declare-more, args-law, file-argument, pickers, draw-vector-export, media-refusal, codec-burst, runtime-stall, digest-bulk, displaced-batch, head-alternative, turn-length, replay-batch | in | | |

**Bodies compared for the uncertain rows (final-src against live-next, `set2-audit/bodies.py`, 18:55):**
- 7 storage-apply: same behaviour (`write_archive` written as `?` then `Ok` instead of `map`).
- 10 job-handle: same behaviour (no function it names differs in its 20 mcp files; live-next's extra lines are newer: `awake_instant` for `Instant::now`, history additions).
- 11 pin-release / pin-all: the checkout release is the same; live-next differs in `apply_command` and `open_transaction_edit` only by newer work (list edit ids, requested edit id, `EditTooLarge`).
- x succession host: same behaviour (no difference in a function it names).

## 🧰️framework (runtime)

Method: `lost-features/scan.py` (names we added since the frozen `src` of 22 December, absent from all of live-next) and `lost-features/per-file.py` (strings and items we added to final-src or gateway-src, absent from the same file of live-next), then `🌉️mcp` strings and `.wit` names of gateway-src against live-next. A change inside an existing body with no new name or string is not seen by these; `final-source.sh` step checks (store agent) cover that.

| Verdict | What | Files (under `🧰️framework/…/🔨️modules/`) | Brought back by |
|---|---|---|---|
| **LOST** | guest state parts `targets`, `sessions` (the gateway asks for both) | `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | `targets/apply.py`, `sessions/apply.py` (store agent applies) |
| **LOST** | decode batching: history decoder stepped in batches, four laws, fixture `history-decode-batch.json` | `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/`, `📡️spr/📜️history/🦀️.rs` | `decode-batch/apply.py` (anchors hold), then `decode-batch/fix-work-demand.py`; not applied by me: store's files |
| **LOST → restored** | codec operations run in bursts (`step_bursting`) | `🔌️plugin/🧠️interpreter/` (5 files) | `codec-burst-apply.py --to`, applied 24 December by runtime; deadline law `02-codec-deadline` still not run |
| **LOST (✏️s side)** | argument `amount` with its labels | `🔨️modules/🛂️manifest/🧮️arg-schema/🤝️shared-arguments/` | `args-declare/apply.py` (`--check` exits 0 without output); for the jobs agent |
| not in by plan | undo and redo refuse over another writer's edit (`other-writers-edit`) | `🌉️mcp/🏠️workspace/🕰️artifact-history/` | `undo-other-writers/apply.py`: on fleet-hold, never green |
| not in by plan | tail of the guest's printed output on a failed turn | `🔌️plugin/🧠️interpreter/🏃️runtime/🎟️call/` | `guest-printed/apply.py`, after this build |
| not in by plan | codec image (packed origin, clone) and its fifth law | `🔌️plugin/🧠️interpreter/` | `codec-image/apply.py`, after this build |
| dropped on purpose | load-units trace (`[load-units]`, `PARENT_DECODE_TRACE`) | ladder, poll session | diagnostic |
| others' change, not ours | import and export capability builders of the MCP catalogue | `🌉️mcp/🗂️catalog/🏭️capability-builders/🦀️.rs` | live-next's text of 23 December dropped them; unchanged by us since 22 December |


### Every step of `final-source.sh` against live-next (`--check`, 24 December)

| Result | Steps |
|---|---|
| applied | all others (runtime-ledger, runtime-batch, combine-ids, the argument steps, draw-vector-export, media-refusal, codec-burst, digest-bulk, displaced-batch, head-alternative, turn-length, replay-batch) |
| not applied | decode-batch (anchors hold) |
| anchor gone only because decode-batch is absent | decode-work-demand, load-trace |
| out by decision | small-error (0 applied, 27 to apply) |
| superseded, **do not apply** | runtime-stall: its `--check` says "would change" two test files, but live-next holds the newer host-awake text of those laws; applying it removes the pause laws (I did it once at about 18:30 and restored both files byte for byte) |

### Import and export through the gateway of live-next

`artifact_export` is there and takes the same `ExportMedia` route as in gateway-src; the gateway's tool names (`artifact_create`, `artifact_export`, …) are the same in both, and neither has an `artifact_import` tool. What changed is others' IO model: `IoEntry` is now `from → into` without an import or export direction, so the catalogue rows read "Convert A to B" (id `from:into`) instead of "Import …" / "Export …", and the JSON import on `artifact_create` matches `from`/`into`. One narrowing: a row's artifact kind is now found only when `from` or `into` has the plugin id as its second segment, so a row of a plugin with another naming has no artifact kind. No capability row or tool disappeared from the code. **Not verified by a run.** The "5 routes corrected in the night of 22/23 December" could not be identified in the ticket's reports.

## ✏️s and 🌎️hub (jobs, 24 December 18:30)

Method: `lost-features/scan.py --scope ✏️s` and `--scope 🌎️hub`, then per file (our added lines of final-src not in that file of live-next) and per artifact the argument ids of every `action_args`/`command_args`. 🌎️hub: nothing. Parsed, not compiled.

| Verdict | What | Where (live-next) | Brought back by |
|---|---|---|---|
| **LOST → restored** | argument declarations: cad `addObject`, `patchObject`, `patchSelection`, `patchCadPlayReference`, `setProjection`, `setSunAzimuth/Elevation/Intensity`, `toggleSun`; note `nudgeSelection`; remodel `importFramePayload`, `importVideoBytesPayload`, `importVideoFramePayload`; lowpoly `setActiveObject`, `setActivePaintLayer`; trinity rewriting `setLodMode` | the editors' manifests | `lost-features/port-args.py`, applied |
| **LOST → restored earlier** | the call of `declare_item_edits` | 15 norm editors | `item-edits/apply.py` |
| **LOST, framework side** | shared argument `amount` (runtime's table): only raster `applyFilter` declared it, and live-next's author takes `params` now | — | nothing to do: replaced |
| replaced | argument declarations now made by helpers (`param_args`, `cad_file_drop_args`, `file_drop`, trinity `verb(…)`, remodel `optional_toggle("locked")`, shooting `toggle`/`text_list`) | cad, remodel, architect, trinity, shooting | — |
| replaced or gone with the author's newer version | verbs that no longer exist: flow `toggleExtension`, `runExtensionAction`; draw `importSvg`; raster `setFilterAmount`; trinity `addRuleClause`, `setLhsJson`, `setRhsJson`; architect `importRegistersCsv` | — | — |

**Jobs, confirmation of steps 10 and 11 (anchors no longer fit):** the added lines of `job-handle`, `pin-release` and `pin-all` were looked up in live-next. `pin-all`: all 137 there. `job-handle`: all but two, both superseded (the deferred-call list now also names `artifact_state`; one deadline is formatted over lines). `pin-release`: all but the four bundle lines, which final-src does not have either (superseded by `pin-all`'s commit door); its vcs error arms are there, merged with `RedoNotShown`. **Both are in.**

### Set 2 step 2, the runtime guard: present, not lost (24 December 18:50, runtime)

`live-next` (compaction and folder storage, 16:49) and the live tree both hold `shortened_document`, its call under the writer gate and lock, and `refuse_dropped_history`. The audit's "MISSING" came from `runtime-guard/apply.py` not recognising the newer form (it reads resolved records since the folder-writers change): running it would have added a **second** `shortened_document`. The script now recognises that form. Both conditions hold together: the save refusal compares the claimed stored history with the next one, and the append under gate and lock writes only when the stored history equals the claimed one; compaction runs inside that lock. Rows `guard-green-fleet`, `guard-red-compaction-fleet`, `guard-red-save-fleet` (law `a_conditional_save_never_drops_history_and_compaction_keeps_a_shortened_log`, package `semio-os-store-sync-folder`) are queued; not run yet. The landing needs no correction for this.

### Framework findings of the freeze scan, judged (24 December, runtime)

40 names and 18 files with lines, all accepted in `lost-features/accepted.json`; **none LOST**. Dropped from this build: undo-other-writers (14 names), guest-printed (5), codec-image (2). Held or diagnostic: decode-batch and the load-units trace (18). Replaced: `amount.number` by `params.any` in the raster `applyFilter` declaration (1); two law lines in the replay and durability tests by their newer text. This replaces the earlier "LOST (✏️s side)" row for `amount`.

Guard law, 25 December: `guard-green-fleet` 00:51 passed 1 of 1 on live-next; `guard-red-compaction-fleet` 00:57 and `guard-red-save-fleet` 01:03 failed 0 of 1 as they must, each with one half of the guard switched off.
