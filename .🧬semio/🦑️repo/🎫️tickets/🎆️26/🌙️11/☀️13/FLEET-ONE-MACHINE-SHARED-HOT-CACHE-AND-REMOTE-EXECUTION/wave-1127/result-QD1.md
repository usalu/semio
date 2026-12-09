# result-QD1: precheck reds of queue ids A-L (12/06)

Counts: 37 reds of ids A-L at the start (exclusions applied). 35 are OK now, plus 8 more that went red mid-run because the tip moved (also OK now). Still red: CB2b (N5f vs in-flight RC1b) and DG4a (launcher file chained on CW1c, which is red and CW1's). No queue line was dropped.

## Method
- `precheck/conflicts.py` must get `../../🗑️generated/H403/train.log` as 3rd argument: without it the in-flight batches (RC1b, CM4r, ...) are not in the simulation and many reds are false (CM2e, H445A0q, ...).
- `🧰️scripts/QD1-autorebase.py` = conflicts_core.py plus a hook: for a stage of A-L (not excluded, not in flight) whose merge is not clean, it three-way merges (refined merge) onto the simulated tip at that stage's landing position and writes the result into the stage tree with base := tip (bak copies in /Users/ueli/semio-wave-sp/1206/QD1/bak, log autorebase.log). A missing base is searched in all stage trees/base dirs and the last 80 git versions of the file; if none exists the min-diff git version is used as approximate base (logged `APPROXBASE`: H445A0q README.md, process-chain test, sidecar ready, json files). A real conflict writes `.conflict/.tip/.stage/.base` into /Users/ueli/semio-wave-sp/1206/QD1/conf for the hand merge (`QD1-resolve.py`, `QD1-cust.py`, `QD1-show.py`). Re-running until stable was needed because other agents move the tip continuously.
- Sanity: every hand/auto merged tree file parsed (`bun build --no-bundle` / json.load), 29 files, 0 errors. No tsc/proof run (proof slots).

## Queue edits (atomic replace, `QD1-qedit.py`)
- EH1a moved before H445A1f; H445A1f deps `H445A0q,EH1a` (H445A1f's edit-health base already contains EH1a's settle code).
- H448a12 deps `OV1b2,H445A0q,BS1d` (its gates base contains BS1d's verdict-reuse code; before this GVF1c/H448a12 fought over the gates file).
- GI1k deps unchanged (tried adding OV1b2, reverted, see Notes).

## Per-stage table
| id | before | action | after |
|---|---|---|---|
| GI1k | chain-conflict:📒️baseline@FX18h chain-conflict:🧪️tests@GVF1c chain-conflict:🪟️overlay@FS1b | guard hooks re-applied: ports type `guard`/`originals` onto the tip's overlay type; chain restored (see Notes) | OK |
| LB1e | chain-conflict:🧺️batch@GVF1c | auto three-way (refined) onto tip | OK |
| BS1d | chain-conflict:🔬️gates@GI1k chain-conflict:🧺️batch@LB1e | gates/batch hand merge: tip's `failFast` port + stage's `verdicts` port; stage's reuse typecheck kept, owners gate block the tip removed not re-added; batch run passes `{verdicts,failFast}` | OK |
| GT1d | chain-conflict:🚦️gate@IN1d | auto refined merge | OK |
| H445A0q | no-base:🧬️schema chain-no-base:🦑️repo@SR2k no-base:🚉️land chain-no-base:🔬️gates@TG6 chain-no-base:🧪️ | auto merges; missing bases (203 not on disk) found in other stage trees/git history, README/process-chain/json bases approximated (min-diff version); fleet-status schema conflict: tip's interactive* keys taken | OK |
| H445A1f | conflict:🚒️edit-health chain-conflict:🧬️schema@H445A0q | EH1a moved before it and added as dep (its base already contains EH1a's settle code); then clean | OK |
| H445Be | chain-conflict:🛰️sidecar@RC1i chain-no-base:🧬️schema@H445A0q | auto merge after RC1i/H445A0q fixed | OK |
| H448a12 | chain-conflict:🚒️edit-health@H445A1f chain-conflict:🧪️tests@SC1s1c chain-conflict:🧬️schema@H445A1f c | gates: tip's refused-limits line kept, stage's duplicate owners gate dropped; tests: both new tests kept; dep BS1d added (its gates base contains BS1d's reuse code) | OK |
| FX18h | conflict:📒️baseline | auto refined merge | OK |
| CB2b | chain-conflict:📡️client@N5f | none possible: N5f is red on `client` against in-flight RC1b (not mine, RC1 excluded) | RED: [chain-conflict:📡️client@N5f] |
| CL2c | conflict:🧫️private-repository | auto refined merge | OK |
| J1d | conflict:🎰️jobserver | jobserver: tip's resize/capacity/debt model kept, stage's `options.onSurplus` + sweep/guard re-expressed on `published()`/`debt` (expectedTokens = max(0, published()+debt-held)) | OK |
| FR1e | chain-conflict:🧬️schema@H445Be | clean after H445Be | OK |
| J2e | chain-conflict:🎰️jobserver@J1d | clean after J1d | OK |
| A1Rg | conflict:🧪️tests | auto refined merge | OK |
| JH2b10 | chain-conflict:⌨️command@MM1d4 | clean after MM chain | OK |
| HR2b2j | chain-conflict:📏️decision@JH2b10 | clean after JH2b10 | OK |
| HR2b4f | live-gone:🎫️capacity | live-gone cleared by OPS2 (probe file dropped from stage); no action | OK |
| FX5a2 | conflict:🗣️messages | messages d.mts: tip's `withheldFieldsV1(row:WithheldProjectV1)` declaration supersedes the stage's looser one | OK |
| FX12b | chain-conflict:♻️replay@MM2a3 chain-conflict:🎫️broker@MM2a3 | broker test: tip's `warden:guard`+`wardenShedding` supersedes stage's `calm`; replay test: tip's scratch SEMIO_WORKSPACE_ROOT supersedes stage's chdir isolation (both took tip) | OK |
| FX16a | conflict:🔬️footprint | footprint test: tip's hermetic injected-kernel test supersedes the stage's python/ctypes rewrite of that test (took tip) | OK |
| HL1 | conflict:🔏️authorizers | auto refined merge | OK |
| CL4a3 | conflict:🏷️file-claims conflict:📜️run-record chain-conflict:🧭️repo-cli@RT1h | file-claims.rs: tip's `observe` replaces `sources` (stage only made it pub; no other caller): took tip; rest refined auto | OK |
| CL4b2 | chain-conflict:🧭️repo-cli@CL4a3 chain-conflict:🚪️entrypoint@RT1h conflict:🏃️script-runtime conflict: | entrypoint.rs: stage's removal of three lib tests kept; tip's new `query_routes`/`catalogue_queries` tests kept in the lib; rest refined auto | OK |
| CL4c2 | conflict:🧒️process chain-conflict:🚀️run-and-projection@RT1h | auto refined merge | OK |
| CM1b2 | chain-conflict:🚪️launcher@SA1j | clean after chain | OK |
| CM1e2 | chain-conflict:🚪️launcher@CM1b2 | clean after CM1b2 | OK |
| DG2b | chain-conflict:🔌️real@CS1b chain-conflict:⌨️command@DG1f | auto refined merge | OK |
| FQ3g | chain-conflict:📥️readers@FR1e chain-conflict:🧬️schema@FQ3c | readers.ts: both `interactive` (tip) and `pace` (stage) params, tick/wall charge uses the tip's per-reader `limit`, `error.budget` kept; schema: both key sets and both messages | OK |
| CM2e | conflict:🧠️memory | clean once RC1b/in-flight stages are simulated (pass train.log as 3rd arg of conflicts.py) | OK |
| AW1c | chain-conflict:⏩️advance@SN1a live-gone:🧪️tests | clean after SN1/AW chain fixes | OK |
| AW1d | chain-conflict:🪟️write-window@AW1b chain-conflict:🧬️schema@AW1b chain-conflict:🧪️tests@AW1b chain-co | clean after chain | OK |
| DG4a | conflict:🧩️image conflict:🧵️lane chain-conflict:🚪️launcher@CW1c | lane/image/launcher: git/refined merges installed; remaining red is the launcher file chained on CW1c, which is itself red (CW1 owns it) | RED: [chain-conflict:🚪️launcher@CW1c] |
| GS1c | chain-conflict:🔏️authorizers@HL1 | clean after HL1 | OK |
| GS1e | chain-conflict:🔏️authorizers@GS1c | clean after GS1c | OK |
| AW1e | conflict:🧾️terminal conflict:🧪️tests conflict:🧪️tests conflict:🧪️tests | auto refined merge (4 files) | OK |
| EH1a | conflict:⏳️wait chain-conflict:🚒️edit-health@H448a12 | wait.ts: both `written?` (stage) and `digest?` (tip) ports; moved before H445A1f | OK |
| H444d | conflict:operations (became red mid-run) | imports union; stage's objects record appended to tip's `disk` status report | OK |
| L5d | chain-conflict:replica@H444d (mid-run) | stage's clash-settlement hunk in replica/🟦️.ts dropped: superseded by the tip's `foldedBelow`/`scanInsideV1`; stage keeps the held-grant upgrade deadline; title shortened | OK |
| FQ1a2 | chain-conflict:worker@FV1b (mid-run) | `qualified` option and qualification kept together with the tip's `implementation` port | OK |
| F3b1b | conflict:session (mid-run) | tip re-taken and the stage's mechanical crate renames (derive_root, retained_clone, control_contract) re-applied | OK |
| F3b7b | chain-conflict:model@F3b5 (mid-run) | Cargo.lock dependency lists: the `semio-framework-value` line replaced by the stage's split crates, tip's other lines kept (8+5 hunks) | OK |
| H440j | conflict:tests (mid-run) | boot.ts import union (adds `stallDueV1`) | OK |
| GVF1c | chain-conflict:gates@H448a12 (mid-run) | after the H448a12>BS1d dep, auto refined merge (a wrong tip-take was reverted from conf/*.stage) | OK |
| FS1b | chain-conflict:overlay@TP1e (mid-run) | cleared once TP1 settled the overlay chain | OK |

## Notes / open points
- Dropped lines: none. Dropped hunks (superseded by tip): FX5a2 messages decl, FX16a footprint test rewrite, CL4a3 `pub sources`, FX12b both test hunks, L5d replica clash search.
- GI1k/BS1d/LB1e family: GI1k's base (RS75) contains OV1b2's closure imports and OV1b2's base contains GI1k's guard hooks (7 guard files are only in GI1k). It is precheck OK in the current order, but if OV1b2 lands before GI1k its overlay file imports `./🔒️guard/🟦️.ts` which does not exist yet: OV1b2 (owner TP1/RS85) should depend on GI1k, or GI1k's guard files should ride in OV1b2. Not changed because it reorders TP1's priority chain; owner decision.
- CB2b: needs N5f first; N5f is red on `client` against RC1b (in flight, RC1 excluded). DG4a: needs CW1c fixed (CW1 owns it).
- The approximated bases (H445A0q README/process-chain/json) make the 3-way result tip + (stage - nearest git version); gates of the land will verify.
- Four OPS2 live-gone stages not touched. HR2b4f was cleared by OPS2.

## Changeset limit check (coordinator question)
- Limit: `maximumEntries: 512` in `🚉️land/🔣️.json` (limits), enforced by `landChangesetV1` / `landVerifyChangesetV1` in `🚉️land/🟦️.ts` per stage (entries whose content differs from base, plus deletes).
- H445A0q has 223 tree files (223 bases, 0 deletes): under the limit, so NO split was made. The 643 that `repo stage test` refused was the proof stage (cumulative tip up to H445A0q, `--proof-stage`), not the stage itself. Proofs of H445A0q therefore use `--proof-stage ... --for <test files>` (272 files) with the same test files passed to `repo stage test`.

## Proof status (coordinator request: `repo capacity run --memory=2048 --lang=en -- repo stage test <stage>`)
| stage | status | note |
|---|---|---|
| H445A0q | unproven (running) | proof stage built with `--proof-stage H445A0q --for` the process-chain test and the two wait tests (272 files); `repo stage test` has sat in the scheduler queue (position 1 after ~40 min, pid 91099). Log: /Users/ueli/semio-wave-sp/1206/QD1/proof/H445A0q.test.log. Read the verdict there; the run is detached and continues. |
| all other merged stages (J1d, FQ3g, EH1a, H444d, FQ1a2, DG4a, BS1d, GI1k, CL4*, F3b*, ...) | unproven | not started: the scheduler serialises proofs and the first one has not been admitted for 40 min; one at a time was requested. Syntax-parse only (29 files, 0 errors). |
Recipe per stage: `conflicts.py ./queue.txt 400 ../../🗑️generated/H403/train.log --proof-stage <id> --out <dir> --for <test files>` then `repo stage test <dir> -- <test files>` (plain `repo stage test <stage dir>` overlays on live, not on the queue tip, so use the proof stage).

## Update: H445A0q re-rebase (coordinator request) and current reds
- Proof pid 91099 was already gone (nothing to kill); no new proof run, as instructed.
- Tip moved again (RX3/RX4/TT1/FV churn). `QD1-autorebase.py` + hand merge: H445A0q (warden/🟦️.ts: tip already imports `queuedRunV1`, tip side taken; texts/schema/ready rebased automatically against RX4c) is precheck OK with train.log as 3rd arg. FV1a2 also hand merged (import union; tip's `cancelled` refusal kept with the stage's remote-truth code); FV2b3, FV2c2, FQ2b cleared by it.
- Still red among A-L at the last precheck:
  | id | reason | owner / next step |
  |---|---|---|
  | CB2b | chain-conflict client@N5f (N5f red against in-flight RC1b) | RC1/N5 owners |
  | DG4a | chain-conflict launcher@CW1c (CW1c red) | CW1 |
  | A1n, A1Rg | the capacity decision/queue code now has a different backfill design in the tip (`easyOn`/`backfillMargin`/`Head::Need` from the RX3 line); the stages' forecast-backfill (`LineHead`, `runs_ahead`, `forecasts`) overlaps it hunk by hunk. Not hand-mergeable without a design decision (superseded vs combined). | design owner (RX3/A1), then restage |
  | HR2b2j | chain-conflict decision@JH2b10; the decision file is simultaneously split by the stage and edited by RX3c/RX3d (idle-orphan reclaim hunks) | restage after A1n/A1Rg decision |

## A1n, A1Rg, HR2b2j against the tip's easy-backfill design

Decision: the tip's `easyOn`/`backfillMargin`/`Head::Need` design is authoritative. Originals kept in `/Users/ueli/semio-wave-sp/1206/QD1/bak/{A1n-orig,A1Rg-orig,HR2b2j-orig2}`; restage scripts `QD1/yield_restage.py`, `QD1/yield_restage_rs.py`.

| stage | intents | outcome |
|---|---|---|
| A1n | (1) forecast backfill (`🔭️backfill` module, forecast fields in decision/estimates/schema/run, queue notes in status and gate) ; (2) explicit yield verb (`repo capacity yield <id>`, marker file, wait-loop hook, catalog, help, argument oracle); (3) upgrade/wait lines naming operation, phase, sizes, reason | (1) superseded by tip backfill design, dropped; (3) superseded by tip `🪧️wait-notice` design, dropped; (2) not on the tip (no yield verb live), kept and re-expressed as new `🤲️yield` module (policy, bilingual texts, request/take marker, tests) plus gate hook, command verb, catalog, help fixture, arguments test and oracle. Precheck OK. Queue line kept (many dependents). |
| A1Rg | Rust twins of (1) and (2), MCP yield tool | Forecast twins superseded by tip `Head::Need` design, dropped. Kept: Rust `🤲️yield` twin (module, test), `capacity yield` in the Rust command, MCP `capacity_yield` build-surface plus fixture, TS-vs-Rust yield CLI test in the status tests. Precheck OK. |
| HR2b2j | generation adoption (main intent, not the decision split) | Decision file kept whole as on the tip. Dropped its hunk on the removed `🔭️backfill/🧪️tests` file and the forecast imports in the gate (now the tip's `🤲️yield` import). Precheck OK. |
| JH2b10 | (collateral) its base had the A1Rg status-test file | base and tree re-pointed from `🔭️backfill` to `🤲️yield`, `backfillSchema` removed. Its remaining red is chain-conflict command@MM1d4 (from MM1b7, outside A-L ownership, QD2). |

Risks: the `🤲️yield` folder name is new and must pass taxonomy admission; nothing was compiled or proven (no proof runs).

## Follow-up: stages downstream of the A1n/A1Rg yield-only change

Scripts: `QD1-autorebase.py` MINE now also covers MM1b7, MM1d4, MM1g-a9, MM1f2d, MM1h2f, MM1h3e (originals in `/Users/ueli/semio-wave-sp/1206/QD1/bak/*-orig`).

| stage | before | action | after |
|---|---|---|---|
| MM1b7 | chain-conflict command@A1n | wait-facts: local `WaitHeadV1` replaces `HostQueueNotesV1["line"]`; command and gate: forecast status lines and `describeWaitDetailV1` suffix removed from base and tree, head passed as `undefined` (tip proves no head earliest start); backfill import re-pointed to `🤲️yield` | OK |
| MM1d4, JH2b10 | chain via MM1b7 | none needed after MM1b7 | OK |
| MM1f2d, MM1h2f | chain-conflict status tests | base and tree re-pointed `🔭️backfill` to `🤲️yield`, `backfillSchema` removed (same as JH2b10) | OK |
| MM1g-a9 | gate chain via HR2b2j, fixtures conflict | gate: `HostQueueNotesV1`, `describeWaitDetailV1` suffix, `notes.line` removed from base and tree | gate OK; fixtures still red |
| CM2a2 | chain-conflict gate@MM1g-a9 | none needed after the MM1g-a9 gate fix | OK |

Still red, handed back to QD2 (M stages): MM1g-a9 `🪜️phases/🧫️fixtures/🔣️.json` (stage doubles `resizeCases` 144 to 288, tip adds `expectedMilliseconds` to estimate cases; it is an oracle-generated fixture, needs regeneration, not a text merge) and MM1h3e (Rust status uses the removed `🔭️backfill` queue notes: live-gone, plus chain on MM1h2f).

## Taxonomy admission of `🤲️yield`

No registry entry exists to add. `🔣️taxonomy.json` lists none of the host-capacity member folders (`🛡️warden`, `🧺️unmanaged`, `🌦️forecast`, `🩻️system-daemons`: 0 hits) and has no `🤲️` entry; admission of a folder emoji is rule-based (RGI or Extended_Pictographic plus FE0F) and `🤲️` is already live as `📏️decision/🤲️lend`. The Rust module is wired by a hand-written `#[path = "../🤲️yield/🦀️.rs"]` in `📏️decision/🦀️.rs` (A1Rg). Not verified by running the land gates (no proof runs).
