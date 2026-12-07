not ready: TR1a (live land code, 5 files, queued last `after IN1c`) is staged and its pure logic is proven, but the precheck prints `chain-conflict:🧬️schema@LB1d` (inherited from LB1d, which still conflicts with live) and the end-to-end batch tests ran on no chain overlay; the ticket-driver half (typed batch-end, crash-safe driver, selftest) is installed and proven, and 6 of the 8 refused stages are requeued at the queue front (FO1e N7g CL1b S2b FS1b FS2a; SR2j and H440i need a restage).

# TR1 (12/06): why the train refuses innocent stages, and the fix

## 1. Dedupe (found before any code)
- A queued, unlanded stack already covers most of A40: `LB1d` (typed `infrastructure` plan verdict and left reason, checkpoint, crash requeue), `GVF1b` (`named` files of a failed typecheck = the staged errors, live reds excluded), `BS1c` (a failing test blames a stage only when the staged files of exactly one member lie in its inputs, verdict reuse across bisection prefixes), `IN1c` (Rust fault kinds: a group that exits without a compile error is `inconclusive`, never red; a run with no failed and one unverified gate is infrastructure), `GT1c`. Live already has typed gate verdicts (`verdict`, `cause`) and `refusal: infrastructure|caused` in `landRunV1`.
- That stack does not land: `LB1d after GI1j,HOLD-RS69`, `LT2c HOLD-RS71` sits in the closure of `BS1c`, and `LB1d` still conflicts with live (`chain-conflict:🧬️schema@LB1d`). Release of HOLD-RS69/RS71 and a restage of LB1d is the one action that lands almost all of A40 causes 1, 2, 4, 5 and the Rust part of 1.
- So TR1a extends that stack (its bases are the `IN1c` tree files) instead of building a parallel mechanism, and adds only what none of the four does: a stage that a run named only by a file name a gate printed is never refused (A40 causes 2 and 3).

## 2. Live change: TR1a (`/Users/ueli/semio-wave-sp/1206/TR1/a`, 5 files, `after IN1c`)
- `🚉️land/🧺️batch/🟦️.ts`: `landBlameGuessV1(sound, named)` splits the stages a failed run names into proven (inputs of a failing test, BS1c) and guessed (only a printed file name points at them); the plan verdict carries `guess`, a plan row `guess: true`, and `landBatchV1` leaves such a stage out with `reason: "red"`, `isolated: false`. A stage found alone or as the last stage of the smallest red prefix, or proven by inputs, keeps `isolated` absent (a real refusal).
- `🚉️land/🧬️schema/🔣️.json`: `BatchResult.left[].isolated` (const false), closed schema, documented.
- New law `🚉️land/🧺️batch/🧪️tests/🧭️isolated/{🟦️.ts,🔣️.json,🐍️oracle.py}`: vectors, a seeded 300-case comparison with an independent Python oracle (written from the rule, round based, no TS code), and two end-to-end `landBatchV1` tests (printed file name leaves the stage out marked `isolated:false` and the rest lands; no names leaves it isolated by the search). Texts needed no change (`batch.detail.named` already names the files in en/de).
- No existing test file edited (reason stays `red`; the mark is additive).
- Proof: the pure plan and blame functions extracted from the staged file run through the new test file with bun (`proof/plan.test.ts` under `/Users/ueli/semio-wave-sp/1206/TR1/proof`): 2 pass, 334 expect calls, equal to the oracle on 5 + 6 vectors and 300 seeded cases. Red before: the same test cannot load against IN1c (`landBlameGuessV1` missing). NOT proven: the two `landBatchV1` tests and the stage-restricted tsc (they need the 13-stage chain overlay; do it after HOLD-RS69/RS71 are released and LB1d is restaged).
- Precheck: `TR1a ['chain-conflict:🧬️schema@LB1d']` (inherited, not from TR1a). Queued last, `after IN1c`; the picker skips it until the chain is clean.

## 3. Ticket driver (installed live in `T/🧰️scripts/H403`, atomic replace, `runq2.sh` untouched while running)
- `batch-end.py`: no text matching. `capacity_only` and the `capacity` retry counter are gone; the decision reads typed fields only: left reason `infrastructure` or a red row with `refusal: infrastructure` + `causes` -> `REQUEUE id infra n/6`; left red with `isolated: false` -> `REQUEUE id isolate n/3` + solo.txt (judged alone); `bound-tests` -> solo; a plain red -> `DONE rc=1`. Old copy kept as `batch-end.before-TR1.py` under the lane work dir.
- `qtool.py` (new): `pop` (atomic queue rewrite, the removed lines go to the ledger first), `restore` (members without a `DONE` after their `START` and not in the queue go back to the queue head, `REQUEUE id cancel`, `END <id> rc=130`; idempotent), `sweep` (restores every ledger whose pid is dead).
- `land-batch2.sh`, `land1b.sh` (new): run `repo land` in the background, `wait`, trap INT/TERM/HUP and EXIT: on a cancel, a kill or a failing batch-end they forward TERM to the child, restore the members and write END rc=130. `SEMIO_LAND_CACHE=$HOME/.l-H403` kept as it was (CW1 owns the cargo path error). A ledger is created from the arguments when the runner did not write one.
- `land-batch.sh` and `land1.sh` are now 3-line stubs that exec the crash-safe scripts, so the running `runq2.sh` already launches every new batch crash-safe (the batch B024754 started before the switch has no trap).
- `runq3.sh` (new, not started): ledger before queue removal, `sweep` each loop, atomic queue rewrites, keeps looping while a ledger exists. Start it only after `runq2.sh` exits or is stopped by the coordinator; two runners at once pick the same lines.
- `selftest-batch.py` rewritten (the old one failed on the current picker already: solo lines are tried alone first). It now covers the picker, 8 typed batch-end cases (including "NOT RUN (capacity)" text in a `caused` result is a refusal, proving no text matching), qtool pop/restore/sweep, and two real runs of `land-batch2.sh` with a fake `repo`: SIGTERM mid-batch gives END rc=130 and both members back at the queue head; a normal run gives DONE/REQUEUE/END rc=0. `python3 selftest-batch.py` prints `selftest ok`.

## 4. Before/after on the real results (`T/🧰️scripts/TR1/replay.py`, output `T/🗑️generated/TR1/replay.json`)
The land-B*.json files predate the typed verdicts, so `replay.py` types each gate line by the one marker its text carries (`[green on the live tree: caused by this stage]`, `red on the live tree too`, `NOT RUN (capacity)`, `cargo itself failed`), then applies the new rules. Replay-only; the live code and batch-end never match text.

| | B194547 before | B194547 after | B094316 before | B094316 after |
|---|---|---|---|---|
| terminal refusals (`DONE rc=1`) | 4 (FO1e SR2j JH1d FS2a) | 0 | 5 (H440i N7g CL1b S2b FS1b) | 0 |
| refused without any solo or isolating run | 2 (FO1e, SR2j) | 0 | 5 | 0 |
| stages named only by live-red or unproven files | 1 (FO1e) | 0 | 5 | 0 |
| owner-less stage-caused lines pinned on a stage | 3 | 0 (named nobody) | 1 | 0 |
| requeued as infrastructure (rust/typecheck unverified) | 0 | 2 (FO1e FS2a) | 1 (F1a2, as capacity) | 6 (the five plus F1a2) |
| requeued solo to be isolated | 0 | 2 (SR2j JH1d) | 0 | 0 |
Honest limits: the replay cannot see the bisection runs that did not write per-stage gate data; JH1d is a real red (confirmed by `[TG2b,JH1d]` red, `[TG2b]` green), so it costs one extra solo run before its refusal. The tests gate detail is cut at 20 lines in the JSON, so lines beyond are not counted. When the whole run is infrastructure (rust fault on the stage that touches Rust) nothing is kept: TG2b and FS1 would wait for the next batch instead of landing with the known-green prefix `[TG2b]` found by the search; follow-up 2.

## 5. Requeued stages (precheck of the first lines of a copy of the queue, `T/🗑️generated/TR1/precheck9.log`)
- Queued at the front (precheck OK): FO1e, N7g, CL1b, S2b, FS1b, FS2a. Their `after` is empty: every dependency had landed when the train picked them. F1a2 was requeued already (capacity 1/3).
- NOT queued, restage needed: SR2j (`conflict:🏪️store`, so LR2b `after LP1b,SR2j` stays blocked), H440i (`conflict:🧪️tests` twice; H444d `after H440i` stays blocked). JH1d is a real red, not requeued.
- B014749's six stages were requeued by the coordinator at 02:46; not touched.

## 6. Follow-ups
1. Release HOLD-RS69 (GI1j, TY2g) and HOLD-RS71 (LT2c), restage LB1d on live: that unblocks LB1d, BS1c, IN1c, GT1c and TR1a, the actual fix of A40 causes 1, 2, 4, 5. Then run the chain proof of TR1a (the two `landBatchV1` tests and tsc).
2. On an `infrastructure` whole run keep the best known-green prefix by probing smaller prefixes instead of requeuing every stage (LB1c's `stop` keeps only a prefix that was already judged).
3. Restage SR2j and H440i, then queue them at the front.
4. Cargo path error `escapes repository` stays with CW1 (SEMIO_LAND_CACHE untouched here).
5. A40 causes 5(b) (live churn invalidating the snapshot) and 6 (capacity admission for rust/tests) are not touched by this lane.
