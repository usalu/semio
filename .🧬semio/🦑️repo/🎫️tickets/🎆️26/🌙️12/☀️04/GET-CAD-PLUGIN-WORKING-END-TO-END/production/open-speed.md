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

## 26 Dec: what could run after the document is visible (by reading `~/.sbc/s`; nothing measured)

**Per object.** 24 to 27 s at 500 objects is about 50 ms per object, end to end. A split per phase of the current build does not exist: the shares above are from site-v9, before patches 06 and 10. It needs one traced open of a guest with names at 150 and 500.

**Order of loading.** DecodeParent, DecodeHead, HydrateParent, then per member (begin, fill, admit), SealMembers, AwaitReplacement: one atomic swap. Nothing is renderable before the swap. Installing members one by one is not an option: a half-loaded document could be edited and saved.

**Objects cannot arrive one by one.** CAD has at most four pane-model members plus drawings and breps. All boxes of a session are in the Shape model member, so they arrive together. Its saved history head holds the whole current snapshot (`verified_member_head`).

**Largest part that could run after visible.** Everything but reading the bytes and decoding the parent and member head snapshots: history decode, hydration, store initializer, replacement. By the old shares that is most of the time (ladder walking, quoting and grant accounting about 40 %, store replacement lane about 30 %, archive load about 8 %).

**Two ways to show it early (none built; estimates are guesses).**

| Way | What | Visible after | Risk |
|---|---|---|---|
| A, page only | keep the last shown scene beside the stored document (same transaction, keyed by its digest); show it read only while the guest loads, input off, progress shown | < 1 s | stale view if digest is not checked; no data risk while read only; a second copy of the scene in browser storage (about 2.2 KB per object) |
| B, guest | publish a read-only scene from the head snapshots before hydration | 2 to 4 s | a second render path over a store that is not installed; guest design and laws |

Neither makes the document editable sooner. For the 10 s target the load itself has to get about 2.5 times faster, which needs the traced split first.

## 26 Dec 23:53: opening timed on v18c (:8803), page side (`speed-tools/open-phases.mjs`)

Saved sessions in `~/.sbc/saved-sessions` (cloned, HTTP cache removed, origin mapped to :8803), headless Chrome, **load 12 to 20** (other builds; the 165-box case took 15.0 s at load 20 and 10.9 s at load 13, so compare only with the load beside it). There is no saved session of 500; 415 is the largest.

| Objects (edits) | load | boot | reading | rebuilding | drawing | all objects |
|---|---|---|---|---|---|---|
| 165 (150) | 13 | 2.6 | 7.0 | 0.2 | 0.9 | **10.9 s** |
| 165 (150) | 20 | 4.2 | 9.5 | 0.1 | 0.9 | 15.0 s |
| 265 (250) | 12 | 2.6 | 10.0 | 0.2 | 1.2 | **14.3 s** |
| 415 (400) | 17 | 2.7 | 16.7 | 0.3 | 2.0 | **22.0 s** |
| 415 (400) | 14 | 3.0 | 17.0 | 0.3 | 1.9 | **22.5 s** |

- **Boot** (before the opening display): about 2 s in two turns, `instance-open` 1.1 s and `activate` 0.9 s, whatever the size.
- **Reading** is guest CPU: 97 % of it is inside turns, the host waits for nothing. About 40 ms per saved edit. The program's counter is linear in the history (14,500 units per edit, about 5.6 per stored byte), so the cost follows the **history**, not the number of objects. Old sessions here are one edit per box.
- **Turns are not short while loading:** `continue` and `patch-ack` turns of 0.9 to 2.1 s. A click or "cancel" during opening waits that long.
- **Drawing:** one `surface-visible` turn of up to 1.5 s at 415.

### To get 2.5 times faster (500 objects: about 26 s today, goal under 10 s). Estimates, not measured.

Boot and drawing are about 4.5 s of it, so reading has to fall from about 21 s to 5 s.

| # | Step | Expected at 415 (of 22 s) | Confidence and what decides it |
|---|---|---|---|
| 1 | Load lane in coarse units: one quote and one grant per history record (or page) instead of per item; no panel rendering during a load | 22 → 16 s | by the site-v9 shares (walk, quoting, accounting about 40 %); a named profile of v19 must confirm they still hold |
| 2 | Open from the head snapshots and hydrate the history **after** the document is visible, in idle slices (the 47b driver); until then no edit, no save, no undo | 22 → 8 to 9 s | the only step that stops opening from growing with the history; largest design work |
| 3 | Boot: `instance-open` and `activate` (2 s constant) | −0.5 to −1 s | needs the named profile |
| 4 | Drawing: all scene pages in one render (patch 40, in v19) | −0.3 to −0.5 s | measured with v19 |

Recommendation: 1 alone does not reach the goal. 2 does; 1 then shortens the time until editing is possible.

## Design core: open from the head snapshots, hydrate afterwards (no code; "read" = seen in the source, "open" = not verified)

1. **Proof that a head fits.** The head is a record inside the same history file, under its commit chain; it states fold version, edits and transitions covered, content revision and snapshot (read). Show it only if every frame checksum and chain holds (a walk without decoding), no transition follows it and the fold version is ours; after hydration the recomputed content revision must equal the head's, else drop the view and load fully. Any doubt: today's load.
2. **Editing before hydration: not in the first version.** View, orbit, select; the editor says it is preparing, with progress; edit and undo wait. Nothing is written, so close, guest stop and a second tab lose nothing; native export = the stored bytes. Later step: edits appended with 46d's tail writer (needs dictionary and last commit, not the edit payloads); undo waits for hydration (worst case about today's reading time).
3. **v15 to v18.** Heads are written by `snapshot_pack` (read); which released version first did is open. Parent or any one member without a current head: today's full load for the whole document, never a mix.
4. **How much hydration.** Viewing: none. Editing and undo in version one: all of it, in idle slices of 10 ms. Keeping old records undecoded until an undo reaches them is possible (the file stores backwards operations) but needs a lazy edit ledger: separate, later.
5. **Turns of up to 2.1 s: the unit is not identified.** Candidates (read): the parent's `DecodeHead` step and `verified_member_head`, each one unsliced step that grows with the file; they do not explain 0.9 s turns at 150. A named profile of the v19 guest decides; then that step gets a resumable cursor and a 50 ms law over the load of the 415-edit session.
6. **Laws.** Against today's load, on 500-edit corpora with undone and redone tails, groups and layers: state, revision, history rows, undo and redo equal at every step; process ended in each phase, then reopen equals; bad checksum, later transition, old fold version, one member without head: full load.

## 26 Dec: what is done per saved edit while loading (by reading `~/.sbc/s`; the v19 named profile has to confirm it)

Covered by the head means: the edit is not replayed, it is still all of the rest.

| Step | Per edit | Cost class | Size per edit (est.) |
|---|---|---|---|
| **Revision digest** (`CommitApplied`/`CommitRedo` → `NativeEditDigest` → `ArtifactCanonicalRecordDigest`) | the edit's canonical JSON (forwards, inverse, metadata) is encoded twice (length, then SHA-256) with a **1-byte output buffer: one encoder call per unit, one unit per job step through the ladder** | over the history, per **byte** | **about 14,500 units: the program's own counter** |
| History record decode | retained decode of the record | over the history, per item | unknown; the counter's first phase |
| Causal seeding (`SeedHistory`) | edit id and each mutation id into the DAG | per edit and mutation, logarithmic | a few units |
| Edit index (`ValidateEdit`) | id into an ordered index, duplicate check | logarithmic | 1 to 2 units |
| `CountApplied`, `FindApplied` | lookups | constant / logarithmic | 2 units |
| Effective digest | one unit per operation without supersessions; **one byte per unit** with them | over superseded operations | small in CAD sessions |
| Commit metadata | revision accumulator row | constant | a few units |
| Replay | only edits after the head (at most 4) | constant | - |
| Member head (`verified_member_head`) | once per member: whole history read byte by byte, one unsliced step | per member, over its bytes | candidate for the long turns |

Nothing found that is copied or folded again over the **whole** history per edit; the cost is linear (7.0 / 10.0 / 16.7 s of reading at 150 / 250 / 400 edits) and the constant is the digest.

**Patch `next-guest/54-record-digest-units.patch`** (not compiled): 64-byte encoder calls (text and byte arrays are copied at once) and up to 64 calls per one-item unit; same bytes hashed. Expected, not measured: units per edit from 14,500 to a few hundred; reading 16.7 → 6 to 9 s at 415 (all objects 22 → **11 to 14 s**), 165: 10.9 → 6 to 8 s, 500: about 26 → 13 to 17 s. The same digest runs for every new edit, so commit and undo may gain a little (not estimated). Numbers and punctuation still cost one call per byte: the next step if the profile shows the encoder.

**Profile:** `speed-tools/open-profile.mjs <saved profile> <host:port>` (self, inclusive, callers, and each turn of 500 ms or more on its own). Its summary is tried on an old trace; the recording is not run yet.

## Why twice, and why at every load (not for v19)

**Twice.** The digest is SHA-256 over a frame that states the canonical length **before** the bytes (`domain | prefix | length | canonical JSON`). The first pass only counts, the second hashes. Both give the same bytes, so one can go only by changing what is hashed (length after the bytes, or bytes kept in a buffer the size of the edit). The digest is the content revision's input and stands in saved heads and in cross-replica checks, so changing the frame changes every revision: a buffer for edits up to a bound (no format change) is the cheap way; it halves the encoder work only.

**What it protects, beyond the archive's checksums.** The history file has a checksum per frame and a commit chain: they prove the bytes are the ones written. The digest is not a check at all on load; it **computes** the revision: the accumulator of applied edits whose value names the document's content (`content_revision`), against which drafts, publications, replicas and the head compare, and which every later edit, undo and redo updates from. It is over the canonical form, so two files with other record encodings give one revision. So the checksum does not replace it, but it does not have to be computed at load for edits the head covers: the head already states the revision, and the per-edit rows are needed only when an undo or a comparison reaches them. Two ways: (a) store each edit's digest with the edit (format addition, old files compute as today); (b) compute rows lazily in idle slices after the document is shown (no format change; the 47b driver), with the head's revision standing until then. (b) is the proposal.

## The same pattern elsewhere (by reading; one byte or item per job step)

| Where | Path | What is per step | Verdict |
|---|---|---|---|
| `canonical-edit/borrowed-digest` | load **and publication** (`advance_history_digest` of every new edit) | 1 byte | patch 54 |
| `ledger/digest` `NativeEffectiveDigest` | load, publication | 1 byte per superseded operation | only documents with superseded edits; same fix applies |
| `composition/open/history` and `history/dictionary` | load, members | 1 byte copied and fed to the frame check, two context checks each, **in a loop** inside a step | per byte of every member history: next candidate after 54; copy and verify runs of bytes |
| `pack` document encoder `advance` (`byte=[0;1]`) | publication, media export | 1 compressed byte | candidate if the profile shows the compressor |
| `canonical-edit/source-identity` | not used on these paths | 1 byte | leave |
| `canonical-edit/borrowed`, `durable-group/planning`, publication metadata | publication | up to 64 bytes | fine |

**Publication turn growing with the number of objects:** none of the above grows with objects (they are per edit). 54 lowers its constant part. The growing part is still unnamed; the v19 profile of one commit at 150 and 500 decides.

## Named profile of the v19 opening (26 Dec, `speed-tools/open-profile.mjs` + `open-profile-areas.py`), guest worker

Exclusive areas (each sample counted once):

| Area | 165 objects, ms | 415 objects, ms |
|---|---|---|
| store initializer (replay authority) | 1395 | 3614 |
| retire / close of loaded data | 1560 | 3576 |
| other (ledger, job and actor machinery outside the areas) | 1946 | 3248 |
| member open: rest (genesis, snapshot, hydrate) | 815 | 1220 |
| member open: history read, verify, dictionary | 1207 | 1590 |
| render and publish | 903 | 1717 |
| store replacement: rest | 610 | 1564 |
| boot: CAD interaction specs parsed from JSON | 749 | 1271 |
| wasm compile | 374 | 862 |
| parent archive load | 247 | 797 |
| **busy** | **9809** | **19475** |

By leaf at 415: job ledger, grant and budget accounting 3625 ms (19 %), clock reads 812 ms (4 %), edit digest 4 ms.

Turns of 500 ms or more at 415: 16, 17.1 s together; longest `continue` 2.0 s (member history read), `instance-open` 1.7 s and `activate` 1.4 s (spec parsing), eight 0.9 s turns (initializer replay with retirement), `surface-visible` 1.3 s.

Ten largest functions by inclusive time, 165 objects (9809 ms busy; turn wrappers and near-identical callers left out):

| ms | % | function |
|---|---|---|
| 5351 | 54.6 | `ugin_runtime_instances::inst_cleanup_turns::plugin_step_live_cleanup_cell::semio_hub_cad::plugin::CadApps::semio_hub_cad_component` |
| 4783 | 48.8 | `cycle::life_cleanup_pumps::RuntimeLiveCleanupJob::semio_hub_cad::plugin::CadApps::step_on_original_caller::semio_hub_cad_component` |
| 4584 | 46.7 | `semio_plugin_reactor_lifecycle::life_cleanup_pumps::RuntimeLiveCleanupJob::semio_hub_cad::plugin::CadApps::semio_hub_cad_component` |
| 4113 | 41.9 | `_plugin_time_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::maintenance_unit_step::semio_hub_cad_editor_app` |
| 3645 | 37.2 | `_time_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::drive_store_replacement_jobs::semio_hub_cad_editor_app` |
| 3224 | 32.9 | `e_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::drive_store_replacement_original::semio_hub_cad_editor_app` |
| 1793 | 18.3 | `mio_framework_job_context_step::component::original_job_decoder::StepContext::original_receiving_outcome_body::semio_framework_job` |
| 1566 | 16.0 | `ginalDecodeState::run_scoped_on_caller::semio_framework_job_context_ledger::origin::OriginalReturnSourceInput::semio_framework_job` |
| 1369 | 14.0 | `s_artifact_cad_cad_mutations::CadMutation::semio_s_artifact_stdio_semio::SemioMembers::drive_initializer::semio_hub_cad_editor_app` |
| 1111 | 11.3 | `rtifact_cad_cad_model::snapshot::component::CadSnapshot::semio_s_artifact_cad_cad_mutations::CadMutation::semio_hub_cad_editor_app` |

Ten largest functions by inclusive time, 415 objects (19475 ms busy; turn wrappers and near-identical callers left out):

| ms | % | function |
|---|---|---|
| 11420 | 58.6 | `ugin_runtime_instances::inst_cleanup_turns::plugin_step_live_cleanup_cell::semio_hub_cad::plugin::CadApps::semio_hub_cad_component` |
| 10020 | 51.5 | `cycle::life_cleanup_pumps::RuntimeLiveCleanupJob::semio_hub_cad::plugin::CadApps::step_on_original_caller::semio_hub_cad_component` |
| 9537 | 49.0 | `semio_plugin_reactor_lifecycle::life_cleanup_pumps::RuntimeLiveCleanupJob::semio_hub_cad::plugin::CadApps::semio_hub_cad_component` |
| 8421 | 43.2 | `_plugin_time_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::maintenance_unit_step::semio_hub_cad_editor_app` |
| 7137 | 36.6 | `_time_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::drive_store_replacement_jobs::semio_hub_cad_editor_app` |
| 6004 | 30.8 | `e_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::drive_store_replacement_original::semio_hub_cad_editor_app` |
| 3562 | 18.3 | `s_artifact_cad_cad_mutations::CadMutation::semio_s_artifact_stdio_semio::SemioMembers::drive_initializer::semio_hub_cad_editor_app` |
| 3000 | 15.4 | `mio_framework_job_context_step::component::original_job_decoder::StepContext::original_receiving_outcome_body::semio_framework_job` |
| 2566 | 13.2 | `` |
| 2160 | 11.1 | `_time_travel_turns::supersede_authoring_and_extension::TimeTravelExtension::drive_store_replacement_unit::semio_hub_cad_editor_app` |

## Do v20's five steps reach 10 s at 500? (estimate, before building)

No, not quite: about 11 s on optimistic assumptions. At 500 about 23 s today (scaled from 19.6 s at 415; a 500 document that opens has not been measured on v19).

| Step | Expected saving at 500 |
|---|---|
| 1 boot: specs not parsed from JSON at start | 1.5 s |
| 2 retirement after the document is visible | 4.0 s (moved, not removed) |
| 3 member history read in blocks | 1.7 s |
| 4 initializer starts at the head | 3.5 to 4.0 s |
| 5 ledger and clock accounting per block, in what remains | about 1 s (overlaps 2 to 4) |
| **Sum** | **about 12 s → about 11 s open** |

What is left then: render and publish (2 s), member open and store replacement outside the history read (3.5 s), parent load (1 s), "other" (about 2 s), compile (1 s). For 10 s one of render or member open must be cut as well; decide after steps 1 to 4 are measured.

## HANDOVER: the document that no longer opens (26 Dec 04:30)

**Finding (named v19 profile of `~/.sbc/saved-sessions/edits500-fails`, 22 s window of the spin; `speed-tools/open-profile.mjs` + `open-spin.py`).** 95 % of the time is one parent hydration, 77 % inside `drive_hydration_retirement`; the owner being closed is **`ControlledRetirement<HistoryFold>`** (`retire!(fold)` in `step_retire_history`; its `close_step` 16.5 %, plus Arc box close and `ControlledCore::next_demand`). One item per step. Not the lookups, not pin refs, not replay ids/order.

**Not known.** Whether the fold retirement is endless or only very slow in the guest. The failing turn released 1,046,093 bytes, about the 1 MiB release budget, so each turn ends on the release limit: if it is finite, `58` (64 MiB) helps; if the same release comes round again, it does not. No capacity or record size was read from guest memory.

**Next step (`59`).** Native law, no types needed: decode the parent `.spr` (`next-guest/57-cad-500-parent.spr`), `history.fold()`, box `ControlledRetirement::new(fold)` and drive it with `drive_hydration_retirement` under the turn grant (harness as in `57a`); count units and released bytes, fail if the released total exceeds a small multiple of the fold's size, print `next_*_demand` where it stands still. Then compare with a 400 parent. `HistoryFold` (`🔗️causal/🔀️transition`) holds `applied`, `redo`, `refused`, `changes`, `checkpoints`, `alternatives`, `supersessions`.

**Patches, all against `~/.sbc/s`, state:** `57` (retirement moves the load cursor; with harness fix and law) — first compile failed in the old harness, fixed, not rerun. `57a` (laws: decoded-history retirement passes 400/500; step-count law passes to 1,200; hydration-to-store and two-author laws not yet reported). `58` (release budget 64 MiB; candidate, not compiled). Fixtures `57-*.spr`, `57-drawn-500.bin` beside them (binary, copy by hand). `47b`, `54` (green), page `47b` as in `speed.md`. Queue: a3ba57b90dc531cea.

**Also open:** the in-session hang after undo/redo (stall message "LocalInteractionQuery … continuation N/16"; not always permanent; my candidate, unconfirmed: the command-log prune is O(records × edits) and restarts on every change). v15 is live and hangs too.
