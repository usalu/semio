# ✅️ State of each change before the merge into live

Rule: what has no green law at the merge comes out of live (or does not go in). "In live" means the text is in the live tree already; `live-next` is cloned from live and holds it too.

| Change | Owner | In live | Law | At the merge |
|---|---|---|---|---|
| runtime-ledger | runtime | yes | green 29/29 | stays |
| runtime-fold v2 | runtime | yes | green 2/2, live: 32 edits, 2 undos | stays |
| displaced-batch | runtime | yes | green 1/1 | stays |
| host-awake, clock | runtime | yes | green 62/62 | stays |
| host-awake, MCP and host crates | runtime | yes | not compiled (`00-host-awake-0`, `-1`) | open |
| runtime-stall | runtime | yes | queued (`00-runtime-stall`); compiles in the note build | open |
| runtime-batch | runtime | yes | never ran (`04-runtime-batch`) | open |
| runtime-succession guest v2, host v4 | runtime | yes | the owner says no law run; the guest laws were noted as 16/16 on 2026-12-23: settle it. Live: 7 successions, 120/120 edits | open |
| replay-batch | runtime | yes | queued; 2,976 bytes at close unexplained | out if red: `replay-batch/apply.py --remove` |
| preview-turn law (contract part 7) | runtime | yes | red by design until correction A | out: `preview-law/remove.py` |
| profile rows 2000/400 | runtime | yes | diagnostic | out or stay, no effect without the switch |
| guest input loop, decode-turns | performance | yes | one law red | out |
| codec-burst | performance | no | 15/15; deadline law queued (`02-codec-deadline`) | open |
| turn-length | performance | yes in live-next (12:42, gateway agent) | green 7/7 (09:50), measured with note batch | in; not compiled there |
| message-poll (linear receiver for a one-message Poll; 181 lock files gain the `semio-framework-io-base64` edge) | performance | yes in live-next (15:0x, `message-poll/apply.py`) | green: input law and wire law on the fleet (turn-src); in live-next not compiled, `--locked` not run, edges checked statically in all 181 | in; compile with the next check (`semio-os-mcp`, `note`) |
| ledger-digest-law: the corpus law of the edit-id digest states up to 64 bytes per unit. Cause of the red: c7d39e7de949 (4 December) hashed 64 bytes per unit and left the law at one per byte; not digest-bulk. Files under `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🏁️publication/📚️metadata/🧪️tests/`: `🦀️.rs`, `🔣️digest.json`, `🧬️digest-schema.json`, `🔬️digest-oracle.ts` | performance | yes in live-next (25 December, `ledger-digest-law/apply.py`); take into `.cache/live-tree/view` | not run: row `ledger-digest-law` queued; corpus hashes checked with Python | open until the row is green |
| head-reload, head-on-load, load-line, load-units law | store | yes | see report-store.md | stays |
| head-alternative | store | yes | queued | open |
| design B (head v2, window, position) | store, jobs, merge, editors | no | queued | open |
| digest-bulk | jobs | yes in live-next (group 1, 12:28) | green 14/14 | in; not compiled there |
| history-listed, codec-deadline | jobs | see report | see report | check |
| media-refusal, file-argument, args-declare, camera-args, args-declare-more, pickers, args-law | gateway | yes in live-next (group 1, 12:28; media-refusal and file-argument were in live) | `args-law` green on live-next (0 violations); `05c` not run yet; not compiled | open: compile of group 1 |
| codec-image | gateway | no | queued (`00-i`) | open |
| stable-revision | editors | no | queued | open |
| plugin_exports! form, fault codes, Process3dMembers, view-verb gating | editors | yes | see report | stays |
| small-error | performance | no | red: 2,976 uncounted bytes per refusal cause (receipts-1 green without it) | out until corrected |
| args-declare-more | runtime, gateway | no | args-law | in with group 1 |

## Notes for the landing

- **"In live: yes" can be out of date:** at 01:51 on 24 December another machine's version overwrote half of `head-reload-fix` (`same_members`, public `same_history`). Run every script's `--check` against live just before the landing and apply again what is missing. After the landing compare the hashes of all landed files at once and again after 10 minutes.
- Corrections of the live-tree session: `next-fixes/` (guest-document-codec, note mutations, the sync file).
- small-error: confirmed as the cause of 2,976 uncounted bytes (10:00); out until corrected.
- **Replica (10:45, report-replication.md section 11, blocker g1-m14-671):** the service restarted by itself at 10:01 and put the fleet's version over local files that were not published. It publishes again (504 files since 10:00, none older than the fleet's). Before the landing: `publishGround` is `ok` and no rebaseline runs. After it: every landed file must stand in this Mac's journal, only then it is safe against the next restart. Never restart the service, never `rejoin`, `rebase`, `undo`, `quarantine` or `confirm`, never unpack the whole backup over the tree.
- Lists for the landing: `live-tree/live-verdict.tsv` (444 back to live-next's text, 552 newer ones of others kept, 18 new, 44 deleted, 8 corrections) and `replication-still-old.tsv` (535 and 2 by hand: bim editor manifest, energy editor commands). Make both again right before the landing.
- **Before the plugin build** the newer files of others (552 and 18) go into live-next, three-way where our text differs, then compile again.
| folder-writers, folder-gate | gateway | yes in live-next (16:50, gateway agent) | green 13/13 (16:49, g1-m16) | in; the mcp part not compiled |
| undo-other-writers | gateway | no | on fleet-hold (worker memory) | open |

## Runtime agent: replay (24 December, about 13:15)

**replay-close** (the replay retires a grant's worth per settlement): green (`replay-close-fleet`, g1-m21, exit 0, 1 passed). Stands alone, does not need replay-batch; the dry run on `live-next` changes three files. To apply with `python3 replay-close/apply.py --root <live-next>` at the next "free" of `report-live-tree.md`. Gain to measure: replacement units of a cold `history_get` for 0 / 1 / 7 / 32 edits (last `Ready n/n` of the load trace, `gateway-final-trace-2`), against 427 + 615 n + 48 n² of the note build "batch"; only a note built with the change shows it.

**Transfer refusal** ("transfer requires an empty output, a transfer-ready frame and a binding matching the effect", 7 laws red on gateway-src too): all failures are one condition, the frame was bound in an earlier Source turn than the one that transfers it. It happens in `PostCustody::run_native` (`🏪️store/🔁️replay/🎮️operation/🧬️native/👁️post`): the frame becomes ready, the call returns the receipt, the next call transfers, and nothing re-binds. A production job step is its own Source turn, so by reading this is a product fault for producers that go through that custody, not a harness fault; which editors those are is not established (note's cold apply loads fine). It exists without replay-batch. Correction (`replay-refusal/apply.py`): the transfer accepts another Source turn of the same Work scope and issuer and still refuses a foreign one; the refusal now names what failed. Applied in `retire-src` only; the row `replay-law-fleet` runs the laws again. **Open until it is green.**

**Decision on the refusal (replaces the relaxed check above):** the transfer check stays strict; `PostCustody` re-binds its ready frame explicitly (`rebind_ready_to_turn`: only a transfer-ready frame, only to a later turn of the Work it is bound to) right before it transfers. Reason: same cost, and no other caller changes. Other callers of `transfer_into`, all unchanged and not examined for the same deferred transfer: `commit-post.rs:81`, durable-group binding `:63`, construction slots `:104`. A second transfer, a cancelled or replaced Work and a foreign Work are refused by the unchanged phase check and the strict binding; new law `a_ready_frame_is_rebound_only_to_its_own_work` pins the identity rule (own later turn yes, foreign Work no), and the replay laws run one turn per step, which is exactly the cut between ready and transfer. **Not** pinned by a law of its own: the second transfer and the cancelled frame.

**Lock files (24 December 13:05):** after the design B scripts run `lock-edges/apply.py --root <tree>`, then `--check`; `message-poll/apply.py` writes its own edges (181 lock files). Workers build with `--locked`, so a missing edge refuses the whole package.

**The other three callers of `transfer_into`** (by reading): all three can be cut between ready and transfer — commit-post prepares the transfer and then transfers only if the call's grant admits it (`once`), so a refused quote leaves a ready frame for the next turn; the durable-group binding chooses the transfer in a later call by construction (`reported`); the construction slots hand the result to the caller in a separate `take_advance_result`. Each gets the same re-bind (`replay-refusal/callers.py`, anchors hold on `live-next`, not applied, not compiled). Open: a law that cuts at each of the three, and the two laws for a second transfer and a cancelled frame after a re-bind (they need a ready frame with a real effect; the frame crate's own harness has none).

**13:10, runtime agent:** `replay-close` is applied to `live-next` (three files, at the "free" of 13:08). Its law was green at 12:58; the open step-floor finding does not touch its code (no construction in it), which the floor check without it will confirm.

**Finding, no change now:** the replay's `ValidateEdit` turns charge more than the heap shows (7 448 B charged against 392 B allocated at the wide wallet, 1 072 against 0 at the small one, 13:17 run). Safe, because a grant is only spent early, but it can cost turns: by these numbers about 1–7 KB of the step's grant per validated edit.

**Landing notes from the plugin errors (24 December 13:33):**
- `lowpoly-commands`: live-next holds the version BEFORE g1-m21's loss reporting, because the exchange code it needs was never published. At the landing look first whether g1-m21 has completed it: if so, take theirs (versions in `plugin-errors.md`) and compile again; if not, ask before replacing their files, since their unfinished work must not get lost.
- `raster-io-formats`: live-next combines g1-m17's and g1-m21's versions; land it only as a combination, never one side.
- `ui_styling` was generated again from its tokens (Rust, Python, TypeScript, CSS; mark colours added, two border colours follow the tokens). At the landing generate again from live's tokens instead of copying.

**replay-refusal + replay-batch, conditions for live-next (24 December 13:38):** (1) `frame-rebind-fleet` green (one Work state through two loans, foreign Work refused); (2) `commit-cut-fleet` read: does commit-post need the re-bind of `callers.py`; (3) the step floor explained and the quoted value corrected; (4) the 752 bytes named, or shown to exist without replay-batch as well; (5) **the `accounted` assertion of the replay law is switched off in retire-src for the diagnostic: restore it and run the whole law once more before anything is taken over.**

**Replay allocations beside the receipt: resolved, not a product gap (24 December, runtime):** the backtraces of `replay-law-fleet` 14:04 all end in the demo fixture's own domain code (`DemoMutation::diff` of `add-n` calls `info`, which builds a note), reached once directly and once from `inverse` through the applier's `advance`. The replay itself allocates nothing uncounted. The batched law now replays quiet (assigning) mutations and keeps its strict per-turn assertion.
**Follow-up, no work now:** a plugin's own `diff` may allocate anything during `Fold`, outside the receipt; and `inverse` runs `diff` a second time per mutation, which may be avoidable cost in cold opens. Its cost depends on the plugin's diff and is not measured.
- 24 December 13:53, coordinator: live tree, one doubled dependency line removed in `🔌️plugin/🧷️companions/🥬️tests-05-4/…/Cargo.toml` (the root workspace could not be read by any machine)
- 24 December 13:56, coordinator: live tree, `🎚️mode/🦀️profile/🟦️.ts` set to g1-m01's version of 23 December (sha256 a735278b…): its export cargoWorkspaceComputePackagesV1 was imported by the ingress configuration, but never published. g1-m01's two Rust files (render with a fourth argument) stay out, their caller ⌨️command/🦀️cargo/📥️request/🦀️.rs is unpublished as well.

**24 December 14:27: replay-law green, 14 of 14** (retire-src with replay-batch, replay-close, replay-refusal, replay-floor; g1-m21). Conditions 3, 4 and 5 of the list above are met. Left before live-next: frame-rebind-fleet, commit-cut-fleet.
**14:25: frame-rebind-fleet green** (foreign Work refused, own later turn taken, no second transfer). Left: commit-cut-fleet.

**replay-refusal and replay-floor applied to live-next (24 December 14:28, runtime, on the coordinator's order):** `replay-refusal/apply.py` and `replay-floor/apply.py`. Laws on `retire-src`: replay 14 of 14 (14:27), frame re-bind 1 of 1 (14:20). Five files changed: the receiving frame, `replay/…/post`, the store's replay initializer and its unit laws, the job construction quote. Modification times before: 20th 14:37, 20th 14:09, 24th 06:56 (two), 23rd 18:21; after: all 14:28:08. No staged file of another worker was newer. The only remaining differences from the green tree in these files are other workers' newer lines (a `diagnostic` method, the remembered construction cause). **Not compiled in live-next yet.** `replay-refusal/callers.py` waits for `commit-cut-fleet`.
- Landing, `process3d-commands` (14:32): same case as lowpoly-commands: live-next holds g1-m04's media commands, since g1-m21's loss reporting is only partly published. Look for the rest at the landing first; never overwrite g1-m21's unfinished files without it. A list of what users lose by both: export and import loss notices of lowpoly and process3d.
- Landing, `fem-2d-editor`: the live tree's editor root lost 17 command registrations; take live-next's file.
- 24 December 15:10: the runner night-checks.py is ended; its open checks are rows of batch-3.json (logs editors/later-*.log). Dropped: the two interpreter timings (01-c, 01-d) and the gateway test programs of the frozen line (08, 09): they are to run from live-next before the plugin build (semio-os-mcp, semio-os-mcp-plugin-runtime, `cargo test`).

**Follow-up, left out of this plugin build: an edit can be refused on a short rest of a turn (24 December 15:40, runtime).** `SharedOriginalStorage::duplicate_into` (`🌱️value/♻️retirement/📦️allocation-return/🔗️shared/📦️original/🦀️.rs:106`) refuses with "original alias duplicate metadata is not funded" instead of yielding. Outcome as read from the code, not reproduced in the app: the edit is refused before anything is committed, the document is unchanged, the edit can be repeated.
Known: the run of 15:36 (`g1-m16`) refused in the UNCUT run of the cut law with copy 67,108,646 against 32 and **work 1 against 3**: only the work rest was short.
Open: (1) whether the harness hands a small fixed work budget or the earlier steps spent it, and whether the neighbour law `mutation_apply_prepares_structural_edits…` is green in the same tree; (2) if production can reach it: yield only when a full turn's work would suffice, else refuse with floor and ceiling; (3) the tried change (yield in both halves) is not right as it was: `alias-law-fleet` 15:28 failed in the existing law `original_election_and_whole_payload_handback_deny_every_unfunded_axis_without_effects` (`original/🧪️tests/🦀️.rs:51`, expects 0, sees 1; not run without the change) and the new law left a payload undrained.
`alias-yield/apply.py` is kept as a record and **must not be applied**. It is in neither `live-next` nor `retire-src` any more.
`replay-refusal/callers.py` (commit-post, durable group, construction slots) is **not applied**: the cut law never reached the cut, so none of the three is proven reachable.

**SEMIO_PREBUILT_COMPONENTS written into live-next (24 December, runtime, on the coordinator's order):** `🧪️test/🧲️fixture-reader` (`🦀️.rs`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🧳️.csv}`). TypeScript law 6 of 6 green; Rust law not run yet (`prebuilt-components-fleet`).

**SEMIO_PREBUILT_COMPONENTS written into live-next (24 December, runtime, on the coordinator's order):** `🧪️test/🧲️fixture-reader` (`🦀️.rs`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🧳️.csv}`). TypeScript law 6 of 6 green; Rust law not run yet (`prebuilt-components-fleet`).
- Landing, `process3d` (15:45, replaces the note of 14:32): io, commands and editor stand together on g1-m21's newer state in live-next, loss notices included. The old import/export section went, and with it one GLB format test: before the landing look whether g1-m21's exchange test covers GLB, else write that test again. g1-m21's exchange test is unmounted, its dependencies are unpublished.
- Landing, `remodel-remodeling-editor` (15:45): the half-connected time cursor (editor, model, frames and report windows) was completed by our merge agent, no origin had it. Check it in the live test (move the cursor, all three windows follow), and tell its author (g1-m01).

## Store agent: design B dry run on live-next (24 December, about 16:10)

A clone of `live-next` (`.cache/native-mcp/design-b-dry`); `live-next` itself untouched. In order head-v2, chain-seed, sparse-window, window-guest, load-window, history-damage, window-law, window-position, history-facts, window-history-refusal: **no conflict**, all applied. `head-alternative` and all four replay scripts (batch, close, refusal, floor) are already in live-next (an earlier line here said `replay-floor` was not: wrong, its script prints the same word whether it writes or only checks). Then `lock-edges/apply.py` (180 lock files). Added after the dry run: `window-flag/apply.py` and `projection-retire/apply.py` (anchors of the second hold on live-next; the first needs history-facts). Not compiled as one tree against live-next's newer files.

## Store agent: a checkpoint crashes two replaying loads (24 December, about 16:25)

`project_envelope_history` runs twice in `replay_envelopes_onto_pair` (check-in replay) and in `store_from_pair` when the pair opens by replay (no usable head); the second run drops the filled change and checkpoint ledgers, whose Drop panics. By the code, not yet shown by a run: what a user meets today with a document that has a checkpoint is a **Check In that crashes** (the `replay_envelopes` codec call traps the plugin instance; a hub materialising natively panics that task) and the same for a **GIS inference** that opens such a document by replay (`store_from_pair`). Opening and editing it in the editor uses the retained initializer, not these functions. Fix and law: `projection-retire/apply.py`; rows `projection-twice-red` / `-green`. Goes into `live-next` once green.

## Store agent: design B combined tree handed to the fleet (24 December, about 16:30)

`.cache/native-mcp/design-b-dry` = live-next of about 16:20 plus, in order: head-v2, chain-seed, sparse-window, window-guest, load-window, history-damage, window-law, window-position, history-facts, window-flag, projection-retire, window-history-refusal, gateway-window, lock-edges, head-due-version (head-alternative and the four replay scripts were already in). All applied without conflict; root, framework and hub locks pass `--locked` (the hub lock had one edge too many from lock-edges, removed by cargo). Not compiled here.

**When a full replay writes a new head.** Never on open and not by a read. The gateway asks after a save, when `history_head_due` says so: no current head, a history move after it, or more than 4 edits after it. A head of an earlier fold version counted as current, so such a file got its new head only at the 5th further edit or the first undo/redo, and replayed fully until then. `head-due-version/apply.py` (law in the history-head suite) makes it due at the first save. A document that is only read keeps replaying. A check-in writes a current head at once: it prints through `snapshot_pack` of a fresh store (by the code; none where the history has a supersession or a checked-out checkpoint).

**Follow-ups for the final report (collected from 24 December 16:30):**
- forms: most ordinary editor commands build their mutations with `expected: None`, so they do not notice another writer's change in between; the imports, `patch-step` and `patch-question-options` carry the value read. Probably the same in other artifacts: worth a count per plugin.
- `semio-os-mcp-plugin-runtime`: 3.9 GB to compile, 364 MB library from generic decoding code instantiated there; find the dominant instantiations, share or box them.
- Runtime: "original alias duplicate metadata is not funded": an edit is refused at the very end of a turn, document unchanged, repeatable (cause open, `alias-yield` must not be applied).
- The stall guard and that refusal quote no floor and no ceiling.
- forms: a table import restores responses also into a closed form (decided: the owner brings back existing answers).
**24 December 16:37: the gateway compiles with design B on top of live-next** (crates-design-b: semio-os-mcp, 1,128 artifacts, 0 errors, copy of design-b-dry). Left: its laws, note and draw, `check --tests`.
- 24 December 16:54, coordinator: live tree, the bun.lock of ✏️s, 🌎️hub and ♻️mit-bestand still named the unpublished plugin nest (package.json of 14:34 does not): its four blocks each removed; workers m07, m11, m21 withheld Cargo for it. 🌎️hub/Cargo.toml:373-375 names three nest members that do not exist either: left as it is, its author is publishing; live-next has none.
- 17:09: the same in 🏢️semio-tech/bun.lock

## Store agent: projection-retire is in live-next (24 December, about 17:40)

**Fault for the final report (in the live tree too, comes with the landing):** a document with a checkpoint crashes a replaying load (Drop panic of the history ledger): Check In (`replay_envelopes_onto_pair`), a pair opened by replay (`store_from_pair`, e.g. GIS inference) and projecting a history twice. Shown by a run: `projection-twice-red` 0 of 3, `projection-twice-green` 3 of 3 (17:33, store-b3).
Applied to live-next behind the guard with `projection-retire/apply.py`: `semio-os-store-text-io` (`🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs`, three lines) and its law in `semio-os-store-sync-tests-2` (`🧪️supersede-replay/🧹️projection-twice/`). Parsed, not compiled in live-next itself.

## Store agent: design B follow-up, windows for documents with named changes (24 December, about 18:00)

This build takes the safe way: a head whose changes name an omitted edit gives **no window**, so a document with a checkpoint or an alternative is loaded whole (correct, only slow; `window-named/apply.py`, law cases `checkpoint` and `alternative`). Follow-up: a change's reference to an omitted edit counts as valid when the head proves the edit is among the omitted ones (the window would carry, or the head would answer, membership), or stays unresolved until the history is asked for. A windowed store already refuses checkpoint commits (`history.windowed`).

## Store agent: what a document opened from its window answers (24 December, about 18:30; read in `design-b-dry`, nothing of this run)

**Verdict: do not let the gateway open by window in this build.** As `gateway-window` stands, the first load of a windowed folder document is refused: `require_reopened_history` (mcp `…/🔀️routing-and-shell-routed/🦀️.rs:1455`, called at `:903` for every first folder load, window or not) compares the guest's `files` answer with the whole stored history, and a windowed store's `files` (`🔌️plugin-app-impl/🦀️.rs:1017`, no windowed check) prints only the window. Answer: `DOCUMENT_REOPEN`, "the reopened editor does not hold the last saved history".

Only the MCP gateway opens by window (`load_window`'s one caller: `history-window/🦀️.rs`, gateway-window). The React shell, the wgpu shell, a hub session (`routing:640`) and a composed document with members (`routing:640`) load whole. The gateway's reload: a command answered `history.windowed` loads the whole log once and is repeated inside the same call (`routing:1184`); `ReplaceDocument` loads whole first (`routing:1171`).

| Operation on a windowed folder document | What happens, by the code | Where |
|---|---|---|
| opening at all | **REFUSED** (see above) | `routing:903`, `:1455` |
| checkpoint commit | store refuses, full load, repeated | store `🚦️cursor-admission…:332`, `📬️command/🧬️schema:185`, `routing:1184` |
| check-in | hub only: never windowed | `routing:640` |
| undo (any depth), redo, supersede/edit past, lane undo, conflict resolution | store refuses, full load, repeated | same |
| switch / create alternative, checkout | refused, full load, repeated (a document that already has one is never windowed, `window-named`) | same |
| history list / `history_get` | guest refuses the snapshot patch, full load, repeated; the code survives the frame (`artifact-app-frames:299`) | `history-view:245`, `routing:1184` |
| details of past states (`ReadDecodedState` parts `document`/`pack`/`dsl` at a position) | NOT verified: no windowed check in the guest (`🔌️plugin-app-impl:963-1000`); reached after `history_get` it is already whole | open |
| read / export of the live document (`ReadArtifact`, `read_session_artifact`, part `files`) while the gateway's guest holds it | **truncated history, silently** (no refusal, so no reload) | `artifact-app-frames:205`, `:711`; `plugin-app-impl:1017` |
| part `ops` | refused `history.windowed`; only the repeat path reloads | `plugin-app-impl:1021` |

**Smaller of the two:** make the window unreachable (do not apply `gateway-window`; no other caller exists): every operation behaves as today, and design B then buys nothing in this build. The fix instead is three changes plus a gateway test run that has not happened once: (1) `require_reopened_history` compares against the window when one was handed over; (2) `files` refuses `history.windowed` in the guest, and `ReadArtifact`/`read_session_artifact` of a windowed guest answer the stored pair (a folder workspace saves after every commit); (3) the gateway law `a_window_opened_document_answers_as_a_whole_one` extended by export, then run.

## Store agent: the guest half of design B without the window, read for behaviour changes (24 December, about 18:40)

Trees: `.cache/native-mcp/design-b-base` (live-next frozen at about 18:00) and `design-b-guest` (the same plus every design B script **except** `gateway-window`; `design-b-guest.sh`). Read: every changed product file.

**Unreachable for a whole-loaded document** (nothing opens by window): `load_window`, `history_window*`, `seed_window`, `keep_window_position`, `window_position`, the `history.windowed` refusals (store dispatch, `snapshot_pack`, history list, part `ops`), the reprojection shortcut, the loader's `covered = 0`, the damage helpers (feature `testing`).

**Neutral:** `applied_seed` equals the identity digest and `applied_omitted` is 0, so revisions are bit-identical (also the six chain-previous sites); `open_from_head` gets `window = None`; head positions and `history_head_state_at` count as before; `applied()` of an ordinary head is unchanged.

**Behaviour that changes:**
1. A head record is of fold version 3 and larger (chain horizon: up to 16 links of id and two digests, about 1 to 2 KB). Saved bytes differ in the head records only; a larger head can move the moment a log is compacted.
2. A head of version 1 or 2 is refused (notice on stderr) and the file is replayed whole, until a new head is written.
3. `head-due-version`: such a file gets its new head at the next save (sync append and the gateway's head courier), not at the fifth edit.
4. Files written with version 3 heads and read by an older build are replayed whole there (the old reader refuses the version).
5. New, never shown: error code and notice label `history.windowed`; new public store APIs `history_facts`, `history_omitted`, `history_windowed`.

`window-read-refusal` (added to the guest half at 18:45): a windowed store also refuses the `files` part and past-state reads, so the gateway corrections need no new plugins. Unreachable for a whole load. It has no law of its own yet (plan item 3 covers it).

No other change of snapshots, revisions, positions, history answers or saved bytes found by reading. Proof by runs: rows `design-b-{sync,text,ledger,history,render}-{base,guest}` and `design-b-note-draw` (queued).

## Plan: the three gateway corrections, next piece after this build (store + merge agent)

1. **Reopen check:** `require_reopened_history` receives the window when one was handed over and compares the guest's edit and transition ids with the window's; the omitted counts must equal the whole log's counts minus the window's.
2. **Reading and exporting load the whole log first:** the guest part `files` and past-state reads already refuse `history.windowed` (`window-read-refusal`); the reopen check of item 1 must therefore not read `files` from a windowed guest (use the part `records`, as saving does), and `ReadArtifact`/`read_session_artifact` of a windowed guest answer the stored pair (`unloaded_read` also when a window is held).
3. **One law over every row of the table above** (open, commit, undo, redo, supersede, alternative, history list, past-state read, live read, export), window against `load_whole_only`, plus `a_window_opened_document_answers_as_a_whole_one`; run on a worker with 4,000 MB.

Merge agent's additions and one correction (by reading `gw-window`, nothing run; lines are `routing-and-shell-routed/🦀️.rs` there):

- **Item 1, how:** the check is `read_history_since(instance, &window.spr)` (part `records`, then the revision digest, which covers every id the guest holds), and it passes when that returns `Some(spr)` whose `history_identity` equals the window's. Drop the clause about omitted counts: the guest reports none, the counts exist only in the gateway's own plan, so comparing them proves nothing.
- **Call sites of the whole-pair read once `files` refuses:** reopen check (`:1424`) and the save fallback (`:687`; a windowed guest does not reach it, it has a baseline and `read_history_since` answering `None` is already a `history-mismatch` fault). `:930` is the hub path, never windowed. `may_drop_history` stays on the append path for a windowed guest (`:672`): check what a verb that drops history does there; the command should have been refused `history.windowed` and repeated whole, the law has to show it.
- **Item 2:** `unloaded_read` gets `holds && !windowed` from its caller.
- **Item 4, head courier (not verified):** after a windowed load `:899`, and after its saves `:709`, the courier gets the whole `.spr` and asks the guest for part `head` with whole-log counts (`:558`). A windowed guest holds fewer records, so this is presumably refused each time and no newer head gets written while the document stays windowed: the window then grows with every save. Either the courier skips windowed guests and writes the head after the next whole load, or the guest answers a head for counts that include the omitted prefix (store's call).
- **Law:** add to item 3 that a windowed document takes several saves and still opens windowed afterwards with a head no further behind than a whole-loaded one.

## Store agent: URGENT, not design B — live-next's guests lack the `records`, `head` and history-digest parts (24 December, about 19:00; by reading, not run)

The gateway in live-next (and live) asks the guest for part `records` on every save of a loaded folder document (`routing-and-shell-routed/🦀️.rs:619` → `artifact-app-frames/🦀️.rs:215`, the error propagates) and for part `head` in the head courier; `🔌️plugin-app-impl/🦀️.rs` of live-next, live and HEAD implements neither (`other => unknown state part`), nor `revision` with `history`. `.cache/native-mcp/{src,gateway-src,final-src,interp-src}` have them: set 2 step 6b (`records-apply.py`) went into the build copy, and the landing kept live's file ("copy-only by design", `live-tree-framework.md:71`). Plugins built from live-next as it is would answer every such save with `unknown state part records`. `records-apply.py` with its source set to `gateway-src` passes `--check` against live-next (five files: plugin-app-impl, history components, kernel history, channel-port, framework lib). Not applied.

**codec-burst applied to live-next (24 December, runtime, lost-feature audit):** `codec-burst-apply.py --to <live-next>`, 5 files under `🔌️plugin/🧠️interpreter`; second `--check`: 0 files to change. Not compiled since.

**codec-burst stays in (coordinator's decision, 24 December):** it is in `live-next`; its instance laws were green this morning, 15 of 15; **the deadline law is open**. It lives in the gateway, so it can still be corrected without rebuilding the plugins.

## Faults found, for the final report: the plugin build's source had never been verified against set 2 (24 December)

live-next's guests answered none of `records`, `head`, `sessions`, `targets` while its gateway asked for all four (every save of a loaded folder document would have failed). Applied today with a contract law (`state-parts-law`: the list, a gateway test, a guest test; queued, not run). The full step list is the first section of `lost-features.md`; 13b preview refusal applied at 18:50 (guest); the compaction guard was a false alarm (present in a newer form); still out: decode-batch (guest), until its laws are green.

## Merge agent: the gateway half as it should be (`gateway-window-2/apply.py`, 24 December, parsed, never compiled or run)

`python3 gateway-window-2/apply.py --root <tree>` runs `gateway-window` and adds the corrections; it refuses a tree without design B's store and guest (live-next today has neither the load window nor the `files` refusal). Tried on copies of live-next's gateway files with `design-b-guest`'s two files: applies, second run says "already applied".

1. **Reopen check:** a windowed load is checked by `read_history_since(instance, window)`; a whole load as before; `load_whole` now runs the same check.
2. **Reads:** no gateway change beyond `gateway-window`'s own repeat: the guest refuses `files`, `ops` and past states with `history.windowed`, the routing loads whole once and repeats the whole command batch before anything is persisted. `unloaded_read` stays as it is (a held guest is asked, refuses, is reloaded). This replaces "answer the stored pair" in plan item 2.
3. **Head courier: no change, my concern is withdrawn.** By reading `design-b-guest`: a head opens by window only as `HistoryHeadState::window()` (ingress `open_from_head`), which hands `(through, except, then, omitted_transitions)` to `keep_window_position`; `history_head_state_at(edits, transitions)` adds exactly those two omitted counts, and `fresh_history_head` writes `through` and `except` for the whole log. So the courier's whole-log counts are answered and the next open windows after the new head. `the_window_does_not_grow_with_saves` is the proof to run.
4. **Law:** `every_operation_on_a_windowed_document_answers_as_on_a_whole_one` over `history-window-operations.json` (history list, past state by checkpoint and by edit ordinal, live read, export, checkpoint commit, undo/redo, revert, restore, edit past, alternative create/switch, checkout). Without a row: check-in (hub only, never windowed), lane undo and conflict resolution (no gateway verb). The edit-past input path `/y` is a guess; if `note` refuses it, both gateways must refuse alike and the row proves only that.
- 24 December 20:10, coordinator: live tree, `🎮️playground/🧭️session/🟦️.ts`: the second `rows` of stagePreparedCutPlaygroundSessionV1 renamed to `replacedEntries` (declared twice; no worker could promote since 19:17)
- 24 December 20:44, coordinator: live tree, `checkout-test/🧭️replica/🗃️census` (three files) taken unchanged from g1-m01: its importer was published at 19:15, the folder never; no worker could promote
- 24 December 20:57, coordinator: live tree, `checkout-test/🧭️replica/🟦️.ts` = g1-m01's version of 19:15 with its unpublished `🗃️census` module (code and schema, unchanged) folded in, because this Mac publishes changed files but no new ones. For g1-m01's author: split it out again once the folder can be published. Both earlier versions: `.cache/native-mcp/safety/checkout-test-replica-*.ts`
- 24 December 21:00, coordinator: live tree, `build/🧹️cache-gc/⌨️command/🟦️.ts`: g1-m01's unpublished `📦️dependency-store` helper (one function, unchanged) folded in, same reason as `🗃️census`; its author can split it out again. Earlier version: `.cache/native-mcp/safety/cache-gc-command-g1-m01.ts`
- 24 December 21:12, coordinator: `checkout-test/🧭️replica/🟦️.ts` set back to g1-m01's exact 19:15 version (0cab7c44). At 21:11:25 the replica had merged that version with my folded one into a file that imported AND defined the census names (3d7c6c06, kept in `.cache/native-mcp/safety/checkout-test-replica-merged-2111.ts`). `🗃️census` reached the workers by itself at 21:01. The folded `cache-gc/⌨️command` was published at 21:02:01 and stays until g1-m01's author splits it out
- 24 December 21:57, coordinator: live-next, trinity rewriting XML importer takes the pair `from_exchange` returns, same bytes as live
- 24 December 22:53, coordinator: live-next, puzzle 5d snapshot import closes its new `rewrite` (cancel, dropped when the owners are staged, counted in terminal_is_empty) instead of the removed `rewrite_execution`; live has the same four stale uses and does not compile there: puzzle-close.py is for the landing copy too
- 24 December 23:08, coordinator: live-next and preview-src, test 🪪️documentless decodes the emitted operation pack (decode_ops_vec) before TransactionPrepare; live has the same line and needs it

**Follow-up, no work now (24 December, runtime): a replay cursor above 16 KiB.** `replay-stall/correction.py` gives the binary receiver's cursor its own allocation. A mutation type whose `M::Receiving` alone exceeds the turn's copy grant is not born in steps: it gets the named refusal `history.step-demand-above-grant`. Its `M`-dependent parts are the typed binding (`M::Cursor`) and the output slot.

**Replay stall, decision (25 December, coordinator):** into `live-next` goes only the boxed cursor, `replay-stall/cursor-box.py`, and only once `bounded_history_read_cursors_obey_the_neutral_law` is green and no other law of `supersede_replay_tests` is worse.
**Follow-up: the named refusal of a step no turn can fund** (preview, report and hydration alike). `replay-stall/correction.py` (v2) is kept and **must not be applied**: it judges the grant a step is entered with, and in production that can be a turn's rest (the time-travel turn gets `min(1,048,576 copy bytes, what is left of the turn)`: `🏇️mounted-owner/🦀️.rs`, `🏛️ownership/🦀️.rs:574`), so it would refuse healthy replays. The refusal takes the turn ceiling as its second argument (the `advance_with_turn_ceiling` convention). Its law needs both cases: a rest below the demand comes back pending; a full ceiling below the demand is refused by name. A cursor whose own size exceeds the ceiling is such a case.

## Follow-up, not for this build: errors formatted into `plugin.internal` lose their value refusal kind (jobs agent, 25 December; by text search, not run)

186 `plugin_sdk_fault` / `plugin_internal_fault` calls in 47 non-test files of the plugin crate (live-next) put an error's or some value's text into the message (an upper bound: the search also counts other `to_string()` arguments), so a violated invariant arrives as an ordinary answered fault. They should convert the error (`into_fault`, which keeps `refusalKind`) instead. Most: 🪆️child/♻️child-retirement-and-return-pump/🦀️.rs (24); 🧵️instance/🪆️children/📥️staging/🚪️ingress/🦀️.rs (16); 🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs (14); 🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs (12); ⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs (11).

Also open: `scoped_command_refusal` (command ingress turn), the retained command job and the reserved routes use `plain_refusal`, which does not look at `refusalKind`, so they still answer a converted violated invariant. A converted `workLimit` "original read issuer is busy" (`try_duplicate`) is answered but not marked retryable.

## Follow-up 1, after this build: the operation wire takes its encoding source with its binary receiver (coordinator, 25 December)

Eleven registrations paired a canonical-JSON source with a binary receiver (corrected today with `wire-encoding/apply.py`; the live-tree session places the same in its merge). Make it impossible: `with_original_binary_receiving(source)` takes the source, `ArtifactOperationWire.source` becomes private; the paired constructors stay. Lines in live-next (25 December 00:2x).

**13 assignments of `.source`** (pass the function to the call instead): `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs:29`, `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/borrowed.rs:266`, `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs:28`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs:128`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs:108`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✍️artifact-editor/🦀️.rs:110`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs:112`, `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs:98`, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/➕️normal/🧭️host/🗑️delete-planning/🦀️.rs:15`, `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/➕️normal/🕹️gestures/🗑️delete-planning-step/🦀️.rs:67`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:75`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:91`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:106`

**13 calls of `with_original_binary_receiving()`** (the ten window configs and the graph member now call the encoded form and are not in this list): `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs:203`, `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs:30`, `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/borrowed.rs:267`, `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs:29`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs:130`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs:109`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✍️artifact-editor/🦀️.rs:112`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs:114`, `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/🗄️store/🦀️.rs:555`, `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/🗄️store/🦀️.rs:571`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:76`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:93`, `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs:108`

**Applied to live-next, 25 December 00:49 (runtime):** `replay-stall/cursor-box.py` and `replay-stall/fixture-wire.py` (two files under `🏪️store`: the binary receiving, the demo store doubles).
**Hydration under a small grant, cause found, not blocking:** `ArtifactHistoryReadRetirement` is 74,080 bytes and its box is released only by a grant of at least that; the fixture grants 65,536 (production 1,048,576, where the same laws pass). Shrinking it means boxing its large inline members (`preview`, `replay`, `loaded_replay`, `finished`) with their births funded; good to have, not done.

## history-decoder-law is in live-next (jobs agent, 25 December; by reading, not compiled or run)

One test file, reapplied with `history-decoder-law/apply.py <tree>`; the decoder is unchanged:
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🧩️composition-and-retained-decode/🦀️.rs`

Row `history-decoder-law` (package `semio-os-history`) is last in `batch-3.json`.

## Design B guest half applied to live-next (25 December, after 01:34)

Scripts in order: head-v2, chain-seed, sparse-window, window-guest, load-window, history-damage, window-law, window-position, history-facts, window-flag, projection-retire, window-history-refusal, head-due-version, chain-previous, window-observations, window-named, window-read-refusal, head-ts, lock-edges. gateway-window stays out. Not switched on: nothing outside tests calls load_window.

Saved files: every head record written from now on has fold version 3 (horizon of up to 16 links, window flag none). Readers without this change see another version, ignore the head and replay the whole history; the pack and the events are unchanged.

Against .cache/live-tree/view: all eighteen source scripts apply to an overlay of the view files (six of the files differ there from live-next before the apply, the anchors hold). lock-edges rewrites lock files and was not run there.

### Files (without the 180 lock files that lock-edges changed)

- 🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts
- 🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs
- 🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚨️vcs-errors/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️backing/🧪️tests/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🎞️event-sourced-history-reprojection/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🗒️draft-config-store-and-checkpoint-identity/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧯️close/📥️lifted/🏪️store/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📚️metadata/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime/📣️metadata/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime/📥️lifted/🏪️store/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🤝️authority/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🏁️publication/↩️inverse/🧪️tests/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🏁️publication/📚️metadata/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/📥️lifted/♻️retirement/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/⚠️failure/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📇️head/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🪟️load-window/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🔢️history-facts/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🧹️projection-twice/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🧹️projection-twice/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🪟️window-load/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🪟️window-load/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🪟️window/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🩹️damage/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🪟️window/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/⚠️configuration/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/⚠️failure/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🧪️tests/🪟️window-refusal/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🧪️tests/🪟️window-refusal/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/📇️head/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/📇️head-record/🟦️.ts

**Applied to live-next, 25 December (runtime), for the view:** `replay-stall/production-grant-tests.py`, two files under `🏪️store/🧪️tests`: `🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws/🦀️.rs` and `🧫️fixtures/🧫️supersede-replay/🔣️.json` (key `productionHydrationGrant`). Both tests passed on the clone at 00:49 and 01:39; not compiled in live-next since.

**Lock edges corrected (25 December 01:40):** `lock-edges` had written the render crate's `serde_json` dev-dependency edge into lock files of workspaces that do not have the crate as a member; `--locked` then refused `🌎️hub`. The script now takes it out there; 179 lock files corrected in `live-next`; root, framework and hub pass `cargo metadata --locked` for the lock. `✏️s` refuses on `rustls` in `live-next` and in the frozen base alike, not from design B.

**Graph member law moved (25 December):** `wire-encoding/law.py` puts it into the graph member crate (`…/🕸️graph/👥️member/🧪️tests/`), on normal dependencies only, so `-p semio-s-artifact-stdio-semio-graph-member --lib` runs it from `🌎️hub`. Parsed, never compiled.

**Head of an unknown fold version (25 December):** `head-version/apply.py` adds `a_head_of_an_unknown_fold_version_is_replayed_and_written_anew` to the history head laws of `live-next` and `design-b-base` (offsets -1, +1, +2 from the reader's own version, 53 bytes inserted behind the position). Rows `head-version-new` and `head-version-old`. Parsed, not yet run. If the old reader refuses, design B comes out of this build.

## Follow-up, not for this build: `✏️s/Cargo.lock` does not load with `--locked` (jobs agent, 25 December)

Older than our work (live-next and the frozen base alike): it needs packages this Mac's index does not know (`rustls`). Nothing we build uses it. `freeze-check.py` reports it as "known, not built" by name, and fails for it again as soon as a component crate belongs to the `✏️s` workspace or a build list names its manifest. To do: make the lock again on a machine that has the index, then take the name out of `known_locks`.

## For the final report: `keepCarriedSourceV1` (jobs agent, 25 December; stays with the owner of the file)

The remote-operation client (`🦑️repo/…/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`) in the live tree and the view does not call `keepCarriedSourceV1`, which renews the lease of an uploaded source while a request waits for a worker; live-next does. This may explain requests whose source was gone. The landing plan holds the file for its owner's approval.

## Publication-history check of the view (jobs agent, 25 December; `lost-features/history.py`)

A line dropped by a version published without a base or on an older one. Real in the view: lowpoly ZIP unpack limit (being fixed); playbook import of `rows`; forms `showResponses` registration; cad argument labels and descriptions of the object and transform commands (g1-m16, 21 December); descriptions of the wfc bitmap `fill-region` and `pick-color` actions (g1-m20, 22 December); the forms editor's declared-action law is no longer mounted.

## Questions for authors (does not stop the build)

- **Trinity rewriting (`g1-m07`, 24 December 02:46, published without a base):** the vector "refused-missing-property" became "missing-property-leaves-the-field" (`🧫️vectors/rewriting.json`). Is it intended that a missing property no longer refuses the rule?

## For the live-tree session (merge agent, 25 December): three files written to live-next
Each was identical to live's text before the edit; parsed only, not compiled.
- `✏️s/🔌️plugins/📋️forms/…/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🧪️tests/🔬️unit/🦀️.rs`: law `question_tables_round_trip_and_refuse_by_place` restored from the base. It needs `question_grid` and `questions_from_csv` (the view's codecs; live's present codecs have neither).
- `🧰️framework/🔨️modules/🧬️schema/📽️projection/📖️rows-t-z/🦀️.rs` and `…/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`: `UiInputNode.maxLength`, `maxBytes`.

**Mixed forms CSV set in the view:** serializer and importer are the older question grid (the g1-m21 14:24–14:52 group is not applied to them), the unit test beside them is the newer one and expects `tables::DEFINITION_COLUMNS`. `export_writes_the_definition_table_one_row_per_question` and `csv_tsv_and_xlsx_read_back_the_steps_they_wrote` should fail.

**Graph member law, original caller (25 December):** the first run failed in the law itself (`original work requires its original caller loan`): an identity with an observer only lends no Work, and the graph vocabulary's semantic encoding charges it. The law now runs `apply_one` and the supersede inside an original turn of the job fixture caller, as `semio-os-store-test-support` does. That caller sits behind the job `testkit` feature, so the rows select `-p semio-s-artifact-stdio-contract-testing` beside the graph member crate, from `🌎️hub`; no manifest or lock file changed. Not compiled.

## Follow-ups from the publication-history sweep (jobs agent, 25 December; by reading)

None of these is in code our landing changes; each also stands in the live tree unless said otherwise.
- TypeScript IO mirrors of writer and animate presentation list no semio exchange rows; the Rust serializers exist.
- wgpu kernel pool: the bound of 1024 pending events on app-step retirement and the law `reservations_refuse_duplicates_and_capacity_atomically` (g1-m17, 17 December) were dropped by g1-m18 (23 December, older base).
- Store replay initialization: reported progress no longer counts digested entries, so it stands still while digesting.
- Plugin command admission: `request_composed_result` no longer refuses a closing command or revalidates its caller.
- Native-build storage: the fold-safe partition guards are gone (blocker `g1-m14-732`, owner g1-m01).

**Graph member law, member born as composed (25 December):** the 04:48 run refused the reopen because the law built its envelope with the document schema `stdio.semio.graph`, while the member store is registered with `stdio.semio`. The law now creates the member with `MemberFactory::create`, which composition uses, and asserts that it opens again before the supersession too. Not compiled.

**Graph member wire, what the law proves and who is affected (25 December):** `semio_s_artifact_stdio_semio_graph`'s only `MemberStoreProducer` is the one in `🕸️graph/✏️editor/🦀️.rs:40` (the type is declared in `✉️base`, the implementation for graph is there), so the law always used it. The unfixed tree passed because neither apply, the supersession, `state_before` nor reopening re-encodes through the installed wire; only a history preview and a report replay do (`verify_replacement_wire`), and `authored_operation_bytes`, which the graph factory leaves to the same wire. The law now asserts that those bytes equal `encode_op`. Rows `graph-wire-green` and `graph-wire-red` replace the `graph-member-*` pair. Of the eleven corrected registrations only the graph member is reachable by a user: history editing of a graph child's operation in composed editors (reasoning wires, DAG, trinity rewriting and jack). The ten config and window-config registrations are on stores that have no history preview or report replay.

**Follow-up, same class as the receiver (25 December 05:00, runtime):** the derived history operation's turn demands `copy_bytes` 28,224 and `capacity_bytes` 27,872 against the law's 16,384 and returns empty progress (`🔁️replay/🎮️operation/🌱️derived/🦀️.rs`, the `!funded(grant,demand)` returns). Irrelevant at the production grant of 1,048,576. No work in this build; goes with the split births and the named refusal with the turn ceiling.

**Replay, closed for this build (25 December, runtime). All files below: "after the build" for the view; not needed before the freeze.**
Applied to live-next: `replay-stall/preview-poll.py` (`🏪️store/⚙️engine/🔭️derived-replay/🔭️history-preview/🦀️.rs`) and `replay-stall/production-preview-law.py` (the preview law file and the supersede fixture, key `maximumPollsPerNestedStep` 2). The preview module was as green with the poll fix as without (01:39: 47 passed, the 4 failed were the known ones). The production law ran on the clone at 05:15: finishes in 1,018 steps, before 12, preview 32, head untouched; 214 steps polled twice. **The version in live-next (bound 2, probe removed) has not run.**
The small-grant preview law stays as it is and **red**: the derived handover demands 28,224 bytes against 16,384.

**Follow-up "replay under small grants", one entry:** receiver shell done (`cursor-box.py`); derived operation handover 28,224 copy bytes; hydration retirement box 74,080 release bytes; births split into steps; named refusal `history.step-demand-above-grant` taking the turn ceiling as second argument (`correction.py` kept, must not be applied); one deadline poll per step (today a nested step polls twice). Risk: a document type with a part above 1,048,576 bytes would hang silently.

## Follow-up: preview turns (not in this build, 25 December)

`preview-turns` is applied nowhere. Law `a_preview_turn_loop_settles_within_eight_turns` (the fixture preview), run `preview-turns-next3` 05:19: the old turn rule 12 turns and 388 calls; a longer loop (stall limit 64) 10 turns and 956 calls. A longer loop is not the way.

**What a turn waits for (diagnostic walk; the exact condition read, not proven).**
- Turns 1 to 4 (producer job) and 5 to 9 (children job) each make one progressing `d:admit` step and then only idle ones: the job's worker-session admission (`RefusedWorkerSource::admit_pending_batch` → `WorkerJobSessionAdmission::advance` → `OriginalWorkerJobAdmission`). The first turn of an admission runs 11 or 12 steps, then one per turn, the last 16.
- By code, inside `authority admission` sits the page reservation of the job's return path (`OriginalWorkerPageReservation::admit_step` → `OriginalJobReturnOrigin::admit` → `OriginalReturnReceiver::prepare`), which asks `cx.admit_original_return_origin()` (return table and "origin current") and answers `false` without a reason.
- A per-turn allowance that is merely used up does not fit: a fresh turn would then fund many steps, not one. One step per new turn points at a handshake with the turn's end (something the previous turn publishes when it closes, for example the return escrow). Which condition it is, is not established; a note at each `return Ok(false)` of those four functions would name it in one run.

**Could it end the loop without idle calls, or need fewer turns.** Today no step says why it cannot move. An answer "not before the next turn" would end the turn at once: that saves the idle calls (cheap) but no turn. Saving turns needs the waited-for thing inside the turn: either everything the admission needs is reserved in one step, or the publication does not wait for the turn's end. That is a change in the job return ledger, not in the command loop.

**What it costs a user.** Measured on a note after 7 edits (gateway-final-trace-2): `action_prepare` 2.7 s in 43 guest turns, 41 of them one wake poll with about 6 M instructions, against 6 turns for `action_invoke` (0.6 to 1.0 s); the runtime agent measured 33 turns of about 70 ms. So a turn costs about 65 to 70 ms and prepare would be near 0.5 s with a handful of turns: about 2 s per action of an agent. Not established: how many of the real 33 to 43 turns are this admission wait; the fixture's 8 of 12 are.

**Worth it:** yes as a follow-up, it is the largest wait left in one agent action; first one diagnostic run that names the condition.

**Limit laws runnable from `🌎️hub` (25 December), prepared, not applied:** `limit-laws/apply.py --root .cache/live-tree/view` (`--check` holds). No manifest or lock change. Lowpoly: the limit laws go into the existing `🔬️limits` module (three move there from `🔬️unit`; the archive law now builds a ZIP that only declares its size), `semio-hub-lowpoly` mounts that same file, and the lowpoly artifact crate re-exports its io crate as `io`. Stdio: the zip and deflate inflation-bound laws get files of their own, mounted by their old test modules and by `semio-hub-stdio-binary`. Parsed on an overlay of the touched files, never compiled. `design-b-guest` and `preview-src` do not hold these lowpoly, zip and deflate texts.

## Export paging, for the view, before the build (gateway agent, 25 December)
Green: `export-paging` 2/2 (05:40), `export-paging-gateway` check (04:56, before the one-function page-size correction in the wire crate: check the gateway group once more from the merged tree). In `live-next` since 05:41. For `.cache/live-tree/view`: `python3 export-paged/apply.py --root <view>`; its `--check` there is clean (all anchors hold).
Files, below `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`:
- `🖥️ui/📄️paged-result/🦀️.rs`
- `🗿️artifact/🦀️.rs`
- `🧬️schema/📄️artifact-tool-schemas/🦀️.rs` (view differs from live-next in its own tests, `snapshot_content_stamp` / `composition_content_stamp` without the `spr` argument; not at the changed lines)
- `🧬️schema/🔣️.json`
- `🧬️schema/🟦️.ts`
- `🖥️ui/📄️paged-result/🧪️tests/📤️export/🦀️.rs` (new)
- `🖥️ui/📄️paged-result/🧪️tests/📤️export/🧫️fixtures/📤️export.json` (new)

## After the build: two laws (jobs agent, 25 December; written into live-next only, not compiled or run)

`after-build-laws/apply.py <tree>`. They do not go into the frozen view.
- playbook: `a_matrix_question_keeps_its_rows_through_every_imported_format` with `🧫️fixtures/🔲️matrix` (the existing law `every_imported_format_returns_the_exported_playbook` already compares rows of a non-matrix block).
- cad: `every_object_and_transform_argument_keeps_its_label_and_description` with `🧫️fixtures/🏷️argument-labels` (suite `cad_editor_view_scene`).

## After the build (merge agent, 25 December): test modules whose crate lacks what they use
Written to live-next; the view stays frozen. Parsed or text-checked only.

| File (under `✏️s/🔌️plugins/`) | Change |
|---|---|
| `📋️forms/…/✳️any/🔗️sharing/🧪️tests/🦀️.rs` | reads fixtures with `semio_framework_pack_json`, no `serde_json` (live's manifest of `…-commands-exchange` has none either). Fixes the E0433 in `unit-forms-054022` |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/…/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` | live's `image` dev-dependency line. Needs its lock edge |
| `📋️forms/…/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` | no edit: live-next already has `semio-s-artifact-stdio-xlsx-base` and `-model`; the view's copy lacks both while mounting the xlsx test. Take live-next's lines and their lock edges |

Same kind of gap, also in live, not written (not tonight's mounts of ours): `semio-s-artifact-nest-3d-run` uses `csv`; `semio-s-artifact-energy-model-mut-model-weather` uses `semio_framework_value_clone_source_testing` and `…_testing_effect_bank`.

**Quiet-runner law, "after the build" (25 December, runtime):** `gwtest-store-sync-native-fleet` 06:19 failed `idle_then_late_send_upgrades_the_host_retained_runner_once` (10 of 11). Timing in the test, not a poll loop: between two `MoreWork` turns the runner stores `scheduled=false` and schedules again, so the old loop could break in that gap and then read `true`. A quiet actor's phase cycle ends in `Idle { deadline: None }`. `runner-idle-law/apply.py` is in live-next (one test file): it waits against a 30 s deadline for a runner that stays unscheduled with an unchanged turn generation, so a real poll loop fails it. Not run yet. No earlier run of this test is recorded in the logs.
