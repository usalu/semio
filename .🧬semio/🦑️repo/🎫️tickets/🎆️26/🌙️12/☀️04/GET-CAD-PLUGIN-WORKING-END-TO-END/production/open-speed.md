# Opening a saved document (2026-12-24)

Marks: **[read]** seen in the code, **[measured]**, **[assumed]**. Nothing compiled or run by me so far.

## Where the time goes

- [read] A head (snapshot plus position, checked against the event log) already exists: `snapshot_pack` seals it into every saved history, parent and members alike, and remakes it after more than 4 later edits.
- [read] Only the parent's head was used on load. Member open (`store/composition/open`) decoded the history and replayed every event from genesis. CAD keeps its objects in members (pane models, topologies), so a box is a member event and every one of them was replayed on a growing model.
- [read] The host drove the load with one `PollDocumentArchiveLoad` per step and slept 32 ms after every poll, also while the load advanced.
- [assumed] The replay is the quadratic part (about 8,700 units per edit at 41 boxes); decoding the event records stays linear. To be confirmed by the test below.
- [read] The status line's total is not an estimate (it grows with what is discovered), so a percent from it would always read about 99.

## Done

1. Member open offers the member history's head to its hydration (`verified_member_head` in `🚪️open/🏭️operation`); absent, stale or undecodable heads replay as before. No new file format and no second truth: the events stay, the head is a sealed record of them.
2. The host polls again at once (one macrotask) while the load advances and waits 32 ms only when a poll brought nothing (`app-channel` archive load; live and `~/.sbc/w`).

## Proof: pending

`✏️editor/🧪️tests/🔬️unit/⏱️open-speed` (suite `commands-engagement`): 10 and 50 boxes with one undone, opened from the heads and with the member heads cut out; asserts equal objects, redo of the undone box and less work; prints both times. Asked `a61a4575d9650d7e2`.

## Cost per commit grows with the session (899 → 2,210 → 3,637 ms at 100, 200, 300 commits)

[measured] 15 s sample of the debug binary `bin-before` between commits 100 and 200 (3,000 samples of the test thread):

| Share | Path | Why it grows |
|---|---|---|
| ~39 % | every **undo**: `commit_transition → install_transitions → reproject → fold_history_for` | the whole event log is folded and re-read. The fast `tail_step` needs a live fold frontier, and group adoption (every composed commit) set it to `None` |
| ~30 % | every **commit**: `ChildContentView::identity_digest` under `publish_mounted_owned_child_operation_unit` | the digest of all members is recomputed byte by byte twice per publication turn, and the turns per commit grow with the history |
| rest | publication turns themselves (ledger, revision accumulator, seeds) | not yet broken down |

Fixes (uncompiled; live and `~/.sbc/s`):
1. `adopt_staged_store_member` keeps the fold frontier when the staged edit joins the fold as its tail (`joined_fold_tail`), so the next undo steps it without folding.
2. `ChildContentRoot` remembers its identity digest; copies start empty and in-place changes reset it.
3. `insert_transition` looks at the last transition before scanning.

Test: `a_session_takes_a_thousand_commits_with_undo_and_redo` asserts the block at 1,000 takes at most 1.3 × the block at 100. Not run. The count-of-objects question is not measured yet.

## One commit of many parts: import and reopen grow faster than the part count

Coordinator numbers (debug, all fixes above): import / reopen 16.8 / 21.3 s at 16 parts, 42.3 / 72.7 s at 32, import 155 s at 64. Undo and redo linear.

[measured] samples of the reopen (binary `2afa961f…`, 16 and 32 parts) and a diagnostics run of 16 parts:

- The load advances in very small turns: the reopen of 16 parts takes about **38,000** native receiving turns, typically granted 1 item and 4 KiB each.
- All of the work runs under `maintenance_ladder_unit_step`. For every single unit step the ladder quotes the demand of the stages before it runs one (`maintenance_unit_demand`, `maintenance_stage_demand`, `maintenance_unit_at`, `retained_grant`: together about a third of all samples). Slot scans (`document_archive_target`, `store_replacement_target`, 64 slots) are repeated several times per turn.
- Comparing 16 and 32 parts, no single function takes over; the shares of member opening (`drive_initializer`, `native_supersession::advance_input`) rise by a few points. So I found **no one quadratic loop**. [assumed] The superlinear part is in the number of turns (member histories, above all the pane model whose one edit holds every part), which I did not count for 32.

**Not fixed, and the target (200 parts under 3 s) is not reachable by tuning.** It needs a design step: a load-time lane that opens members in batches without the ladder's per-unit quoting and with grants sized for a load (the grants exist to keep a turn short, which an 8 ms slice already does). I did not start it: it changes the core of loading days before the launch and I cannot compile it in a loop.

Cheaper things to check first, in the release guest: how the 11.5 s of the browser run split between guest work and host round trips (the poll no longer sleeps 32 ms while the load advances), and showing the picture as members arrive instead of when all have.

## Stage 0: the reopen in the release browser (site-v5, installed Chrome, Playwright, one tracing run each)

[measured] Script `stage0.mjs` (session scratchpad; long-session pattern), main-thread `Worker` traffic and Chrome tasks of the plugin worker:

| Objects | Editor usable | All objects | Worker busy | Host posts | Host waiting before the first reply, sum |
|---|---|---|---|---|---|
| 45 | 2.1 s | 6.3 s | about 5 s | 139 | 0.15 s |
| 100 | 2.8 s | 12.3 s | 10.5 s | 171 | 0.56 s |

The reopen is guest CPU, about 100 ms per object; host round trips are not the cost. (The 45-object busy figure is half of the 10.3 s first counted, which counted nested task events twice.) Longest worker task: 0.8 s.

## Stage 1 (written, not compiled or measured)

The turns were already time-budgeted (8 ms per maintenance pass); what each unit costs on top is the ladder walk that quotes the stages. After a productive archive-load or store-replacement unit the pass now repeats that unit up to 16 times before walking again (`maintenance_load_unit_repeat`), re-quoting only its own demand, with the same funding checks. Expected gain from the native samples: at most about 1.5×, well short of the targets; stage 2 (members in groups) is where the order of magnitude has to come from.

## CPU profile of the release worker, reopen of 100 objects (V8 sampler, 9.7 s busy, 65,000 samples)

The shipped wasm has no name section, so functions were identified by the strings and source paths their code refers to (`who.py`; names are identifications, not symbols). Shares are of all busy time.

| Share | Function (index) | What it is |
|---|---|---|
| 61 % | 84268 → 84271 | the maintenance ladder unit step, everything below it |
| 32 % of those | 84274 → 84376 | the unit that actually runs; the rest of 84271 is walking and quoting |
| about 15 % | 905596 … 906388 | retained-return grant accounting, mostly called from the ladder |
| 7.7 % | 84270 | demand quoting |
| 22 % | 84382 | store replacement: member open (73298, 11 %) and store initializer replay (87057, 8 %) |
| 25 % | 84379 → 87901 → 86624 → 86647 | the archive-load lane that carries 84382 |
| 4 % | 104655 | CAD panels and scene bodies rendered while loading |
| 1 % | 918582 | JSON parsing |
| 39 % | outside the ladder | reactor turn and runtime wrappers (14705, 12581, 18832), no single function above 6 % self |

[measured] No function exceeds 6 % self time (top: 84271 at 5.8 %). No hashing, JSON/base64, tessellation or boolean function stands out. [assumed] So there is no single fix: about a fifth of the time is the loading work itself; the rest is the machinery around very small units (ladder walk, quoting, grant accounting, turn wrappers). That is what stages 1 and 2 remove: fewer, larger units.
For a named profile: build the guest once with `strip` off (names survive; wasm-opt keeps them).

## Stage 2, first part: a load lane in the ladder (in the live tree, not compiled)

`maintenance_ladder_passes`: while a load is live a pass may take 24 ms (else 8 ms); after a productive load unit it alternates the two load units (archive load 24, store replacement 14) directly, without walking and quoting the ladder, and walks again after 64 or when neither has funded work. Input, cancel and polls are served between turns as before; funding checks and grant accounting per unit are unchanged.

Not done: opening members in groups (one grant and quote per group), coarse scene updates instead of panel rendering during a load (4 % of the profile), grant accounting per unit (about 15 %), stage 3. The turn's own deadline still ends a pass, so the 24 ms only counts where the turn is that long.

## Head, and where the 47 s of 400 edits go (site-v9, saved session `edits400`, copy)

[measured, native debug, 50 boxes] The member head is used and is not the lever: head 700k units / 593 polls / 29.6 s, full replay 733k / 690 / 31.4 s. Member open there takes about 170,000 single steps, one ladder unit each.

[measured, browser] 0 % at 3.6 s, 99 % at 7 s, document saved and 415 objects at 47 s. The scene appears 0.5 s after the load ends, so publishing and tessellation are not the time.

CPU profile of the worker, 10 s to 40 s (always busy), functions identified by the strings they refer to:

| Share | What |
|---|---|
| 84 % | under the maintenance ladder unit step |
| 31 % (of all) | the store-replacement lane; inside it the store initializer's replay grows from 14 % (8 to 16 s) to 22 % (24 to 32 s) |
| 8 % | the archive-load lane |
| about 40 % | the ladder itself: quoting about 13 %, grant accounting about 10 %, its own walk 9 % |
| 2 % → 12 % self | one 235-byte function without any string, called from the initializer replay |

[assumed] That last function is a walk through the history pages per record (`ArtifactHistoryLedger::seek_slot` / `slot_page` walk linked chunks), which makes the replay quadratic in the number of edits: it is the only share that grows like that. Not proven without names.

## The patch `next-guest/06-load-speed.patch` (applies with `patch -p1` on `~/.sbc/s`, not compiled)

It runs one member's open steps back to back for up to 8 ms per unit and adds the ladder load lane (both load units without re-walking and re-quoting, 24 ms passes). It does not address the growing replay walk, the initializer (which already loops turns inside its job step in this source), or the percent: 99 % is still reached after a sixth of the time, because the guest's total counts records and not time. Expect well under 2× from it; the 5 s target needs the replay walk and fewer ladder units, which needs a guest with names to aim at.

## Named profile (site-v10, `edits400`): the growing function, and `next-guest/10-load-speed-2.patch`

[measured] 8 s to 32 s, self time of busy: `ArtifactHistoryLedger<MutationEnvelope>::seek_slot` 9.9 % on average, 3 % → 11 % → 20 % → 24 % over time; `store_replacement_target` 3.9 %; `now` 2.5 %; `StepLedger::visible_source_remaining` 2.1 %; initializer step functions of the CAD store 1.7 %; `drive_store_replacement_jobs` closure 1.7 %; host encode/admit 1.4 %; clock import shim 1.2 %; `StepLedger::retained_grant` 1.1 %; `StepLedger::fuel_remaining` 1.1 %. Caller of `seek_slot`: `ledger.get` from the initializer replay's `turn_inner`.

Cause [read]: the replay reads transition `n` and then `n - 1`; the ledger remembered one position and could only walk forward, so every step back walked from the front: quadratic in the number of history transitions.

Patch 10 (applied to the live tree; dry run clean on `~/.sbc/s`; not compiled): `seek_slot` walks back from the remembered slot when that is nearer (law `positional_read_laws`); the two ladder target scans visit only occupied slots (`occupied_from`).

Percent (`10-load-percent-host.patch`, against `~/.sbc/w`, not applied): paced by elapsed time against 22 µs per saved byte, so it passes 90 % at the expected end instead of reaching 99 % after a tenth. Not type-checked.

[assumed] Estimate after patch 10: 415 objects about 22 to 25 s (29 s now), 100 objects about 5 to 7 s. The targets (2 s, 5 s) are not reached: what remains is spread over the per-record turn machinery, with no function above 4 %.
