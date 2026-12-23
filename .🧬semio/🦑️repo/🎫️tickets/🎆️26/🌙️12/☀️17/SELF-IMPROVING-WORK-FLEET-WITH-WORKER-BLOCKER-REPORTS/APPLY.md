# 🧭️ Round 11: order after "promoted" (written 12-21 03:05)

Trigger: the sibling reports the native install as **promoted**. Expected after 04:30 at the earliest, after a new cut once g1-m12's daemon has been quiet for 15 minutes. Until then, nothing Rust, nothing Cargo, no JSON that Rust includes, and no further TypeScript that touches the repo-mcp closure: every such change makes every worker refresh at once.

## Gate and one install (parent, 12-21 06:45)
- **When.** Not before the native published at 06:33 (`fb1d489b`) is promoted, the fleet runs it, and the paused workers are back. Then wait for a quiet moment. The sibling gives the signal.
- **What.** One set that becomes the core of one shared install, never several:
  - Stage 1 S1-01 to S1-07, as one set, with the lock keeper's `Cargo.lock`;
  - its test batches;
  - the serve predicate;
  - native inputs plus stage causes (step 7 and 7b);
  - the install-door fix (g1-server-1192). It is built: 5 batches, 17 files, none Rust-included (`scratchpad/install-door/manifest.json`, report `install-door-stalls-round11.md`).
    - Batch 2 must land in one go: the green-heal schema, the watcher, the real ports and `🚦️ready/🟦️.ts`, which goes b1eb3228c0ec → a98b29dbc9b8.
    - It lands after stage-causes 2.
    - My rerun: door 7/7, heal-door loop 8/8, green-heal 20/20, stage-cause wiring 6/6; strict parse ok.
    - The order of `🚦️ready/🟦️.ts` is: native-inputs 1 → stage-causes 2 → install-door 2.
  The window and the file list are agreed with the sibling first.
- **The sibling agreed (12-21 ~07:00).** The window comes from the sibling after three things, realistically late morning:
  1. g1-server goes back to b39454b6;
  2. the trials run on m10 and m16;
  3. promotion and the returns are done.

  The install also carries:
  - **R1**, merged by hand with the serve predicate's Rust-included reason code, so there is one native rebuild;
  - from the sibling's side, m06's crate split of repo-cli (session, resident client and fleet command each in its own crate);
  - m13's held `revise_waiter` (capacity ledger).

  Keep the paths of those last two out of my list. The sibling sends their file lists before the window and checks my final combined list for overlap.
- **Combined manifest (12-21, ready).** `scratchpad/combined/manifest.json` has 30 batches and 163 paths in landing order:
  1. Stage 1 S1-01 to S1-07 as one batch;
  2. the Stage 1 tests, S1-08 to S1-19;
  3. the serve predicate;
  4. native inputs;
  5. stage causes;
  6. the install-door fix;
  7. r1-serve 1 to 4 as one batch, then r1-serve 5.

  Land it with `landing/land.py --manifest=…`. It now deletes files marked `removed`, keeps rollback copies per batch, and its dry run tracks the state the earlier batches leave. Clone `scratchpad/combined/v` holds all six sets, against the unchanged clone `b`.

  Verified:
  - strict parse;
  - `cargo check` of repo-cli, replica-daemon and materialization;
  - the 54 changed tests;
  - a sweep of the 392 unchanged dependent tests. It found 6 Stage 1 consumer regressions, now fixed in S1-18 and S1-19 and in batch 1.

  `Cargo.lock` needs one line from the lock keeper (`combined/cargo-lock.diff`). The sibling confirmed:
  - no overlap;
  - m06's split keeps my paths;
  - the door rule (`sealedExactSourceV1` without a start time) stays.
- **Added to the same install (parent, 12-21 ~09:00)**, built in clones on top of the combined set and appended after its 30 batches in this order:
  1. **causes2 (g1-server-1191, rest):**
     - the cause in the record itself (`ready-timings.json` `runs[].cause`, schema field from r1-serve);
     - `why-not-ready` shows the last cause;
     - a reserved budget line in the failure log.

     Scratch folder `scratchpad/causes2/`; report section in `stage-causes-round11.md`.
  2. **status-dup (1 file, before strict-check):** live `🌐️remote-execution/🚢️status/🟦️.ts` (e40230ea8774) declares `reportRemoteExecutionDemandV1` twice (12-20 12:36). V8 refuses the module; bun silently keeps the second, best-effort version. The fix removes the first (→ ae7de5e6470f). Its tests (sidecar 8/1, fleet-ranking 11/0) match the original exactly, and the strict parse is ok. Without this fix, the strict check would hold the file back. Folder `scratchpad/status-dup/`.
  3. **strict-check:** the strict V8 parse moves into the repo's own admission check, so every landing goes through it. It has its own test and an oracle. Scratch folder `scratchpad/strict-check/`; report `strict-parse-check-round11.md`.
  4. **mesh-shell:** `shell` is removed from the mesh gate completely: the `Verb` variant, the policy entry, its texts, schema and tests. A request naming it is refused as an unknown verb. Scratch folder `scratchpad/mesh-shell/`; report `mesh-shell-removal-round11.md`. The user has been told, and it lands unless the user objects.

  Each set is checked against the combined list and the sibling's for overlap before the window.
- **Final manifest (12-21 10:40):** `scratchpad/final/manifest.json` has 39 batches, 212 entries and 187 paths. These groups each land as one batch: causes2 1–2, causes2 3–4 and mesh-shell 1–2. Land with `landing/land.py --manifest=scratchpad/final/manifest.json`.

  Verified in `final/v` (all ten sets) against `final/b`:
  - the dry run shows no drift;
  - the clone matches the manifest;
  - strict parse and `node --check` are ok;
  - `cargo check` of repo-cli, replica-daemon, materialization and fleet-command passes;
  - `cargo test`: fleet-command 11/11, materialization 3/3, replica-sidecars 23/23;
  - the 65 changed test files fail only where `b` fails too (533 pass).

  The live `Cargo.lock` was untouched. `Cargo.lock` needs the one line in `final/cargo-lock.diff`. The list was sent to the sibling for its overlap check.
- g1-server-1199 is on the blocker list: the node stdin test is flaky, so a before/after comparison of that file needs a rerun.

Already in the tree: the 18 TypeScript batches of round 11, landed 02:18 and journaled 02:46 (see `landing-round11.md`), including Stage 0 below.

## Priority after "promoted" (parent, 12-21 04:10)
1. **g1-server-1191, causes recorded.** Every failed or stalled stage run records its cause in its record and in its blocker report: the first real error line, the exit code or signal, and who stopped it (supervisor, warden or timeout). Tests: a run killed by the supervisor and a run that ends without output both carry a cause. This is built in a clone after the native-inputs work, because both touch the readiness stage records.
2. **g1-server-1192, install-door stalls.** Once causes are recorded: what does the door wait for at 34–72 MB?
3. **The serve predicate and Stage 1** as below. A promoting worker still admits its recovery operations (tools setup, tools verify, doctor), so that it does not lock itself out.
- **To the sibling, with adoption:** g1-m16-442 (signing).
- **Tomorrow:** move the strict-parse check (`scratchpad/landing/strict/parse.mjs` and its test) into the repo's own checks, so that every change goes through it.

## One window, in this order, back to back
The window is agreed with the sibling first. The sibling's file list is checked for overlap, and the sibling gets my file list before the window opens.
1. **R1, the Rust-included schemas of the worker room** (`🏃️execution/🧬️schema/🌐️remote-execution.json`, `🔬️checkout-test/🧬️schema/🔣️.json`; plan in `scratchpad/admission2/APPLY.md`). Then check C1.
2. **Stage 1, the content-addressed state cut-over**, as one batch including its Rust files and `🏛️sealed/🔣️.json` (section "Stage 1" below, built by the promotion agent in its own clone).
3. **The serve-current-tree predicate**: one rule in the load report, the readiness record, `why-not-ready`, the checkout worker and the client message (report `serve-predicate-round11.md`, manifest in `scratchpad/serve-predicate/`). It lands with Stage 1, because its "serve with the last complete state" half needs the Stage 1 trampoline.
   - **Built and checked (12-21 04:00).** 5 batches in `scratchpad/serve-predicate/manifest.json`:
     - the predicate (3/3);
     - the checkout `begin`;
     - the agent load report;
     - the full worker message in the client;
     - the scheduler passing that message on (42/42).
     The strict parse is ok.
   - **Not built: the Rust-included part.** It goes in the R1 window, merged by hand:
     - the reason code in `🏃️execution/🧬️schema/🌐️remote-execution.json`, the same file as R1 (`need.ledger`, `gateWhy`);
     - the readiness schema and `🚢️fleet-status/🩺️why-not-ready/🔣️.json` and its Rust reader, so that readiness and `why-not-ready` show "not serving until promoted" or "serving the previous state";
     - removing the unused `refusal.implementation` text from the checkout-test schema, also part of R1.
   - **Known risk until Stage 1:** while a worker promotes, it refuses every job up front, including `tools setup`. A refusal without a reason code shows up as "excluded by headroom".
4. **S9, the scheduler learns `need.ledger` and `gateWhy`.** Then the sibling restarts the scheduler on g1-server, together with the restart its own install needs. Then check C2.
5. **S10, S10b and the post-install test-file steps.** Then check C3 on the first worker that has installed them.
6. **S11 and S12.**

7. **Exact repo-mcp stage inputs, taken from cargo dep-info** (my part, built after the serve predicate because both touch `🛰️sidecar/🚦️ready/`). The stage digest covers exactly the files the native build reads:
   - every `.rs` file, `Cargo.toml`, `Cargo.lock` and `build.rs`;
   - every file a crate's dep-info lists, which includes `include_str!` and `include_bytes!` targets.
   Tests: a JSON file outside that set leaves the digest unchanged, and one inside changes it. The input list is derived, never written by hand.
   - **Interface for the sibling:** I export `readyNativeInputDigestV1(tree, inputs)` and the sibling calls only that. It returns the digest over exactly those inputs. `inputs` is the dep-info path list that the promoted generation records, so worker and generation hash the same set. A new `include_str!` always comes with a `.rs` change, and `.rs` files are always inputs.
   - **Built and checked (12-21 05:30).** 2 batches in `scratchpad/native-inputs/manifest.json`, based on live `🚦️ready/🟦️.ts` bd3cf9a6987b, which becomes 0a82231ae08a. Batch 1 must land in one go. Module test 7/7, readiness test 4/4, strict parse ok. Report: `native-inputs-round11.md`.
   - **7b. Stage-run causes, g1-server-1191** (built 12-21, report `stage-causes-round11.md`). 3 batches in `scratchpad/stage-causes/manifest.json`, 13 files, none Rust-included. They land right after native-inputs, because the `🚦️ready/🟦️.ts` base is 0a82231ae08a, the native-inputs output.
     1. The `🔬️stage-cause` module: schema, extractor, vectors, Python oracle and test. Nothing imports it yet.
     2. The blocker report keyed on the cause, plus the readiness loop. These must land together because `readyBlockerCauseLineV1` is removed.
     3. Tests: the blocker report, `🧷️failure-log` and the loop wiring.

     My rerun in the clone: stage-cause 10/10, blocker report 14/14, loop wiring 6/6, failure-log 13/13; strict parse ok.

     Effects to expect:
     - Open readiness blockers get new summaries, and so new fingerprints, once.
     - A new per-origin file, `ready-causes.json`.

     Not built yet:
     - `cause` in the Rust-included `🚦️ready/🧬️schema/🔣️.json` (`Timings.runs`). This goes in a Rust window.
     - `why-not-ready` reading `ready-causes.json`.
     - A reserved budget line for the cause in the failure log.
8. **The sibling's adoption of the promoted green generation** comes after step 7 has landed (agreed 12-21 03:40). The sibling's files are `💻️client/🔌️mcp/📥️installation/🟦️.ts`, `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/` and the promotion-needs-test-proof rule. My changes stay out of those files.

Every batch runs through `scratchpad/landing/land.py`: drift refusal, rollback copy, import check before and after, rollback on failure. Each set was first proven on a full APFS clone without symlinks, with every failure compared against an unchanged clone.

## After the window
- The workers adopt the green generation that the install flight publishes from the new code, instead of promoting it themselves. A worker without it runs `SEMIO_REPO_SEAL=promote repo` once, in the quiet window.
- **Offload proof:** three different workers, one small test each, with the normal command; report run id, worker, duration and output. Start only when three workers are ready **without** a refresh. No attempts before that (parent's instruction, 12-21 03:00).
- **Measure again:** refresh duration and peak memory per worker after a small TypeScript change, compared with `repo-mcp-refresh-measure-round11.md`.

# 🧩️ APPLY: content-addressed sealed state (round 11, batch after the install)

Status in one sentence: **Stage 0 is built and tested (additive, new folder only); Stage 1, the cut-over of every reader of the snapshot text, is NOT built** and cannot be split: while it is half applied the loader, the trampoline, the fallback and the compiler lane would disagree on the format and every `repo` command on every machine would stop. Land Stage 1 in one go while the fleet is quiet. Nothing here is in the tree; drafts live in `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/draft/🌳️state/`.

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. "live sha" = first 12 hex of the sha256 of the file in the worktree at 12-20 21:3x.

## Stage 0: additive, two steps, no behaviour change, no Rust

| Step | Files (new, no live sha) | Notes |
| --- | --- | --- |
| 0.1 | `🏛️sealed/🌳️state/🧬️schema/🔣️.json`, `🏛️sealed/🌳️state/🟦️.ts` | schema first, then the module that reads it. Not included by Rust. |
| 0.2 | `🏛️sealed/🌳️state/🐍️.py`, `🏛️sealed/🌳️state/🧪️tests/vectors.json`, `🏛️sealed/🌳️state/🟦️.test.ts` | oracle and tests (11 tests, 129 expects). Run: `bun test --timeout 200000 ./<path>/🟦️.test.ts`. |
Rollback: delete the folder; nothing imports it.

## Stage 1: cut-over, one go (BUILT and tested in a full clone 12-21 06:30; nothing in the live tree)
Full report: `stage1-cutover-round11.md`. Files: `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/stage1/out/` (mirrors the repo paths). Manifest with the live base sha of every file: `/private/tmp/claude-501/s/894398857286/scratchpad/promotion/stage1/manifest.json`, the format of `landing/manifest.json`, 17 batches of at most 5 files, definitions first.

| Batches | What | Rule |
| --- | --- | --- |
| S1-01 to S1-06 | 28 code, schema and README files: state module and schemas, closure type and loaders, compiler lane, sealed store and promotion, trampoline, launchers, fallback, recovery commands, Bazel and retained-Rust and warm-pool environment | **Atomic with S1-07.** They cannot be split (one format, no old reader): between the first and the last file `repo` commands fail. Land together while the fleet is quiet. |
| S1-07 | **Rust batch**: `🔏️closure/🧱️materialization/🦀️.rs`; included by Rust: `🔏️closure/🧬️schema/🔣️.json`, `🧱️materialization/🔣️.json`, new `🧱️materialization/🧪️tests/manifest.json`; crate `📦️packages/🦀️rust/Cargo.toml` | Every worker rebuilds. `Cargo.lock` needs the path-only refresh of the lock keeper (the crate drops the unused `io-base64` dependency). |
| S1-08 to S1-17 | 46 test files (5 deleted: `📖️lazy-reader`, `📥️stream`) | After the cut-over, five per step; each imports only files of earlier batches or of the live tree. |

- `🏛️sealed/🔣️.json` is **not** changed (not needed); the files of the serve-predicate work are not touched. Overlap: `🏛️sealed/🚦️trampoline/🟦️.ts` gets the recovery rule (`tools setup`, `tools verify`, `doctor` run from the last complete state and never promote first; a readiness stage still promotes) and the new `🧬️recovery.json`; merge by hand if the serve predicate edits that file.
- Order inside S1-01 to S1-07: any (files land within a second each; import health is by definitions-first order). Apply with `landing/land.py` (drift refusal against `base`, rollback copy, import check).
- **Rollback:** restore every file of S1-01 to S1-07 to its `base` sha from the replica history (`path-history.py`), delete `implementation/contents`, `leases`, `roots` and the new manifests; the old store files are untouched until the quiet time passed.
- **Tests:** in the clone 563 pass and the 73 failures are identical in the unchanged clone; Rust 3 pass; strict parse ok on all 58 TypeScript and mjs files. Measured (three repetitions, load 37 to 70): cold 306 s to 113 s, written 562 MB to 103 MB, peak memory 1.7 to 2.2 GB to 0.6 to 1.0 GB, start without change 990 MB to 190 MB; first start after an edit and start while the tree changes: wall time unchanged (CPU equal).
- **Not built:** use of the last complete state while a new one is prepared (only the predicate), source snapshot reuse, measured memory instead of 2048 MB, streaming capture. **Untested here:** Bazel, warm pool, retained Rust, native materializer through `repo`, Windows, Linux.

## First start after landing (no reader for the old format)

- The new trampoline looks only at the new store (`state/`). It has no pointer, so it promotes from the live tree: the same path as a store without snapshot today. Cold, with one pass and shared contents, it writes about 65 MB once instead of about 507 MB. On this machine the first command is slow (minutes under load) but runs; a blocked tree ends with exit 75 exactly as an empty store does today.
- A worker must never be left without a sound snapshot: land it only after the install flight published a green generation built from the new code (g1-m14 publishes), so the worker adopts a ready state from the fleet store instead of promoting; otherwise run `SEMIO_REPO_SEAL=promote repo` once per machine in the quiet window. The old store stays on disk until the new state is committed, so processes that already run the old door finish.
- The 12-20 21:3x rule of the parent session: no second format, no old-format reader: the old `implementation/<entry>/<digest>.json` files are only collected, never read.

## Conditions of the parent session (status)
1. Shared files not changeable through a copy: read-only store (0444, hash on every use), copies by clone or real copy, never a hard link (tests: read-only, tamper removed and refused, `nlink` 1, other inode, edit of the copy leaves the store). Windows and Linux: Linux `FICLONE` (btrfs/xfs) else copy, NTFS has no clone so it is a real copy; only macOS was run here, Linux and Windows are unrun and need their own run of `🟦️.test.ts`.
2. One state: defined in the schema (`oneState`): one read generation, a final stat pass, held-back files named in `held` with live and proven sha; tested (held keeps the proven content through collection). The capture rounds that retake the next state already exist; not changed.
3. Use the last complete state at once while a newer one is prepared: predicate `ownSourcesUnaffectedV1` (every manifest digest of the needed entries equal) and the line `using` (state, age, next) are built and tested; the trampoline wiring is Stage 1 and not built.
4. Latest version only, never one in use: `collectStatesV1` (current plus leased) tested, including leased states and contents.
5. Fixed 2048 MB: replaced by a measured value in the design (see the report); not wired.

## Window plan agreed (12-21 ~12:45)

The sibling's `next-install-window-plan.md` is in the shared notes. Its steps:
1. my 30 batches (163 files);
2. my 9 additions (24 files), then "landed" with the entry shas bcc0133fc50c / 481629b89c16 / ba24add25920;
3. the sibling's Rust set (about 110 files, one bootVersionV1 = 57);
4. the lock step;
5. adoption on my native inputs;
6. item 8 and the proposals;
7. the clone guard.

The parent changed the shape: apply all of it in a fresh guarded clone first and rerun there, then land everything as ONE batch. `land.py` now takes `--repo=<root>`. Clone apply: `land.py 1 39 --together --manifest=…/final/manifest.json --repo=<clone>`. Live: the same command without `--repo`. At 12:45 the dry run 1–39 against live showed 0 drift. Still open: the overlap check against the 24 files of step 5.

Timing and live mode (12-21 ~12:25): back to back with a check between batches (`--together`), the half-landed state lasts 66 s. The new `--one` mode first checks every base through the whole chain, then writes all 187 paths in one pass (0.13 s), then runs one import and strict-parse check; if that fails, all 39 batches are rolled back in reverse. Verified in a copy: after the landing the paths equal `final/v` (187/187); after a rollback 39→1 they equal `final/b` (187/187). Rollback copies are kept per target root. The adoption list (23 files) overlaps only at `🥾️entry/🟨️.mjs`, which the sibling bases on bcc0133fc50c. Live landing on the sibling's signal: `land.py 1 39 --one --manifest=…/final/manifest.json`.

## Set 40: worker-status-program (12-21 ~13:35, g1-server-1205)

`/private/tmp/claude-501/s/894398857286/scratchpad/worker-status-program/manifest.json` has one batch of 3 TypeScript files: `👷️worker-status/🍎️macos/🟦️.ts`, `🧪️program.json`, `🧪️lifecycle.test.ts`. Starting versions f184f97190f0, 916152acfe38, 057ee5176ea5. It lands right after batch 39 of `final/manifest.json` and shares no path with any other set. In the clone: `land.py 1 1 --together --manifest=…/worker-status-program/manifest.json --repo=<clone>`. Live: the same with `--one`. Details are in `readiness-list-round11.md`.

## Set 40 landed early; role-state batch (12-21 ~14:15)

- **Set 40** landed live at 13:53:27 with `--one`, after the sibling's OK (the hub publishes again since 13:51:49). Live shas: 83f83ba69208, c2293014d62a, 2a3a113e170c. Live lifecycle test: 12 pass, 1 fail, and that one (during-silence) fails without the change too. Set 40 is out of the window now.
- **Role-state batch** (g1-server-1206 remainder): `scratchpad/role-state/manifest.json`, one batch of 28 files (5 new). It comes in the window AFTER the sibling's set. Its bases are the sibling's healer and loop versions, my batch-38 mesh versions and my batch-31 why-not-ready versions. It was built in clone `final/r` (my 39 batches, set 40 and the sibling's healer and loop files).
  - bun: 158 pass / 4 fail; the 4 fail without the change too.
  - cargo: loop_rule 3/3, readiness 12/12.
  - Python oracles clean, strict parse ok.
- **g1-server-1210:** cargo in a clone writes the live `.cache` through the `build-dir` symlink. A clone run needs `CARGO_BUILD_BUILD_DIR` as well.

## Set 40 on the workers; rollback incident (12-21 ~14:45)

- **m18 after set 40:**
  - Both worker-status attempts (13:07Z, 13:27Z) no longer fail with "Unknown command". They stall silently and the supervisor kills them after 910 s and 836 s.
  - The old service drained at 13:07:31Z and no new one has started, so m18 now runs no worker-status service.
  - Likely cause: the service now really runs through the consent host and waits for the macOS consent. Filed as g1-server-1211.
- **Rollback incident:**
  - At 14:43 `land.py rollback 1 --dry` ran for real, because rollback ignored `--dry`. It restored only `🧪️program.json`; the other two files had been changed by someone else at 14:29 (a FleetHost preflight).
  - Repaired by 14:44: program.json is back at c2293014d62a; the live lifecycle test passes 16/0.
- **Tool fixes:** rollback now honours `--dry` and is all-or-nothing per batch. Rollback copies are keyed by target root and manifest (`rollback/<repo>-<manifest>/<batch>`).

## Rebase of the 39 batches onto live (12-21 ~15:45)

- Five paths had changed live (13:12–14:54, by others). Each is rebased with a 3-way merge onto live:
  - `🏛️sealed/🚦️trampoline/🟦️.ts` → febd61efaa61;
  - `refresh-idle.test.ts` → 6abfebc3ae08;
  - `👷️worker/🟦️.ts` → 529ed1307aec;
  - `🚢️fleet-status/🧬️schema/🔣️.json` → d7ada01d48cf;
  - `🚦️ready/🩺️workers/🟦️.ts` → 2052b4ea4687. This one needed a semantic merge: live moved the file reads out of the row builder and added an async reader, so the R1 `serving` read now goes through both readers and is passed into the row.
- Manifest updated; the previous one is kept as `final/manifest.before-rebase-1500.json`. The dry run of 1–39 against live shows 0 drift.
- Fresh live clone `final/w` (`.cache` a real folder) with all 39 applied by `land.py --together`: 39 batches, 78 import and strict-parse checks ok.
- 57 test files run in w and in an unchanged live clone: w 320 pass / 26 fail, live 313 / 26, the same failing files. The differences are only improvements: serving 4/0 (new), trampoline fallback 18 vs 17, why-not-ready 13 vs 11. The two exact-source tests and the trampoline tests match.
- Window order agreed with the sibling: my 39 → the sibling's set → role-state → service-verb, plus the host-ensure step before item 9.

## Window batches after the sibling's set (12-21 ~16:30)

Order: my 39 → the sibling's set → **role-state** (28 files) → **service-verb** (17 files) → **host-step** (27 files) → the sibling's item 9. Manifests are in `scratchpad/{role-state,service-verb,host-step}/manifest.json`. The sibling has checked every base against its window clone. The README is rebased onto the sibling's 7f34c85c6883, and the identity schema onto live f5e0072d14e3.

- **service-verb:** the read-only gate verb `service`. No arguments and no input; it answers launchd state of the semio labels, host presence, mode and signature, and the last TCC lines of our identifiers. Gate stays at 39 and boot at 57; the catalog is rebased onto live (which added `lost`).
  - Tests: mesh 57/57, Rust sidecars 25/25, Python oracle 159 checks with 0 mismatches, boot gate test 11/11.
- **host-step (g1-server-1217):** readiness stage `fleet-host` before worker-status (identity ensure), with the typed host state `built`/`present`/`missing`/`grant-pending`/`not-applicable` in `🔐️consent/🏠️host/🚦️readiness/🧬️schema/🔣️.json`, read through `hostReadinessV1()`.
  - provision.sh calls the same command. The grant is narrow: Files & Folders → Documents Folder, plus Network Volumes on workers. Full Disk Access is removed for the host.
  - Temp-HOME build test: built, codesign verifies, and the second run reports present (0.5 s).
  - On a copy of live with my 39 batches: host-readiness 8/0, identity 12/0, fleet-host 3/0, worker-status 3/0, consent-blocked 6/0, Python oracle ok.
- **Worker-status preflight:** confirmed on m11 (14:26Z). It refuses without a host and leaves the running service (pid 86756) alone. m18 has run no service since 13:07:31Z and waits for the window.

## Host-step extended with the consent texts (12-21 ~17:30)

- The coordinator decided that no text offers Full Disk Access any more. Every consent text first says to click Allow on the dialog, then points to Files & Folders → Documents Folder (plus Network Volumes where the store is a network volume).
- Texts about the replica agent name the process that is actually responsible, read from the INSTALLED `tech.semio.fleet.replica.plist`. If its first ProgramArguments entry is the host, they say "Semio Fleet Host"; otherwise they name that program (e.g. `/bin/sh` on the older plists of g1-server and m22); unreadable gives "the program of tech.semio.fleet.replica". The logic is one shared function, `responsibleProgramV1` in `🏠️host/🟨️.mjs`, plus a shell twin in provision.sh, with 10 shared vectors and a plistlib oracle. Launcher texts still name `repo {identity}`.
- `host-step/manifest.json` now has one batch of 38 files (9 new). The previous version is kept as `manifest.before-texts.json`. All bases match the sibling's window clone. The README and identity schema 3-way merges were redone after a copy from the work clone had overwritten them; the results are identical to before (f7e61b018641, bc641823a57f).
- On a copy of live with my 39 batches, all pass with 0 fail: host-readiness 8, identity 12, responsible-program 2, consent 17, failure 21, consent-blocked 6, fleet-host 3, worker-status 3. Topology has the same 11 failures with and without the batch. `bash -n` and strict parse ok.
- Worker-status preflight confirmed on all four workers: m11 (14:26Z), m07 and m14 (15:25Z) have no host and keep their running services. m18 has no host and no service since 13:07:31Z.

## Fast follow: fsmonitor daemons (g1-server-1223)

The global `core.fsmonitor=true` makes every test repo start a `git fsmonitor--daemon` that never exits: 56 were found on the hub, and 90 stage folders were left behind. The fix is being built in clone `final/g` (live + my 39):
- one shared git-spawn helper with `-c core.fsmonitor=false`, plus a scan test;
- teardown in the tests that create repos;
- a new collect class `fsmonitor-daemons`, whose dry run is the census.

The coordinator decided this goes into the **fast follow with item 10**, not this window (the window's rerun has already started). The gate cannot count the daemons today: no verb lists processes or TMPDIR, and `leaked-processes` only sees trees of ≥64 MB. So the census is the dry run of the new class after the fast follow installs, then the real collect, with counts before and after.

### Host-step README rides with item 2 (2026-12-21)

The sibling's item 2 README `4cc0a174abba` already holds both host-step paragraphs (narrow grant; `fleet-host` in the stage list): its first 1342 lines equal the host-step README `f7e61b018641` byte for byte, followed by the new section "No put without its base". The README entry was removed from `host-step/manifest.json` (now 37 files; previous version `manifest.before-readme-4cc0.json`), so landing item 2 lands the paragraphs and the host step no longer writes the README.

### Fsmonitor fast follow (g1-server-1223), built 2026-12-21

- Manifest: `scratchpad/fsmonitor/manifest.json`, one batch, 269 files (6 new), sources in clone `final/g`; list with base → new in `scratchpad/work/changed-sha.txt`; build and base check `scratchpad/fsmonitor/build.py`. No overlap with the window sets. The lock-settle test moved live at 20:29, rebased by a clean 3-way merge: 77315ae308f3 → ac37ed60b2d2 (strict parse ok).
- Helper `🔨️modules/🏃️process/🧰️tools/🌿️git/🟦️.ts`: `gitSyncV1`, `gitOutputSyncV1`, `gitV1`, `startGitV1`, `gitArgumentsV1`, `GIT_PINNED_ARGUMENTS_V1` (`-c core.fsmonitor=false`, declared in `🌿️git/🧬️schema/🔣️.json`); scan test `🌿️git/🧪️tests/🟦️.ts` (`unpinnedGitStartsV1`, 22 vectors, Python oracle). 402 starts in 250 files converted; `.mjs`, Rust and Python pin inline.
- Teardown fixes in the stage, git scratch and checkout-snapshot tests; collect class `fsmonitor-daemons` extended (temp-root daemons over 1 h, orphaned daemons by exact pid, stale `stage-*` folders; never the worktree). Dry run on the hub: 13 daemons, 180 stage folders (3.2 MB).
- Proof with a hub-like global config: 10 daemons during 12 git-heavy tests before, 0 after. Tests: 242 files identical, 10 better, 7 changed for non-git reasons (timeouts in the baseline, no provisioned Python in the clone).

### Incident: `--one --dry` wrote live (2026-12-21 20:38:55–20:39:20 CET)

The dry base check `land.py 1 1 --one --dry --manifest=fsmonitor/manifest.json` wrote all 269 files into the live tree, because the `--one` path did not honour `--dry`. Rolled back with `land.py rollback 1` at 20:39:20; all 269 files verified at their bases, the 6 new files deleted, the empty folders under `🌿️git/` removed. `land.py` now exits after the base check on `--dry` ("dry: every base matches, nothing written"), confirmed on the same manifest. Parent and sibling informed.

Aftermath: at 20:39:42 a replica re-applied 2 of the 269 files (the lock-settle test and the `@semio-tech/process/tools/git` package entry) to their new content. That left the entry re-exporting `startGitV1` and `unpinnedGitStartsV1`, which the base module does not have. Both were restored to base at 20:42:34, from the rollback copies in `landing/rollback/4164e740-5ab489cf/1/`. All 269 then stayed at base through eight checks from 20:42:57 to 20:45:21. Filed as g1-server-1224 (replica applies a superseded head per file).

### Landing tool split into a read-only check and a write-only land (2026-12-21, coordinator's order)

- `landing/check.py` is read-only: `check.py <first> <last> [--manifest=] [--repo=] [--imports]` checks every base through the chain; `check.py rollback <batch>` says whether a batch could be rolled back as a whole. It has no write calls. All base checks and dry runs use only this tool from now on.
- `landing/land.py` only writes. It runs its own base check before writing and refuses any argument containing "dry" (exit 64). The previous version is kept as `land.py.before-split`.
- `landing/tests/no-dry-writes.py` runs on a throwaway copy:
  - every mode of both tools with "dry" in it leaves all mtimes and hashes unchanged (repo, sources, manifest, rollback folder);
  - an AST scan finds no write path in check.py;
  - `land.py 1 2 --one --together` still lands both batches (a write, a new file and a removal).
  - Result: PASS, 12/12.
- The sibling was asked to split its `land-ours.py` and `handover-land.py` the same way.
- The 269 paths are watched from 20:47 to 21:17 by `fsmonitor/watch.py`. Every path that comes back with the set's content is restored to its base, and each restore gets a row in `fsmonitor-republish-ledger.md`.

Cause of g1-server-1224, from the store (sibling): no other replica was involved. The hub replica fb1d489b treated the quick restore of two files as an unproven revert. Its stamp protection put its own head back at 20:39:42, and the restore went out only at 20:42:40. 1224 is linked to the sibling's item 2 in this window (content written after the apply wins in a replica that has run continuously since the apply), with the test vector "write a set, restore it within 30 s in a running replica, every file publishes its restore".

Store check: `repo replica verify --json` printed nothing in 10 minutes and was stopped by the timeout (filed as g1-server-1226: no path filter, no progress). The last event per path rests on the sibling's store reading: the bases, at 20:39:39 and 20:42:40. The live hashes and the 30-minute watch confirm it.

Watch result: from 20:47 to 21:17:25 there were no republishes of the set's content on any of the 269 paths, so the ledger has no rows.

### Window clone: new ready-test failures (2026-12-21, reported by the sibling)

- **"a stopped current attempt replaces the historical failure tail…" (ready tests :1012): real, caused by my set.**
  - causes2 (`🚦️ready/🟦️.ts` 22dc4f28ae75, line 1227) closes the `-stalled` mirror with the stage cause line by design, but the test expectation was never updated.
  - My earlier comparison missed it: in the old clone the file did not load at all (symlinked root manifests), identically in base and after the batches.
  - Fixed in the host-step version of the test: the expectation now requires the cause line ("stopped by supervisor … / vom Aufseher … gestoppt").
  - Row: `🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` b5b1501010db → c58a8e8d3256 (was 21e6f5a9dd5d); previous source kept as `host-step/new/10-🟦️.ts.before-cause-mirror`.
- **"a stage that only counts seconds…" and step-overdue "…far past its bound… (en)": not reproducible in my clone.**
  - My clone `final/h` holds live, my 39 batches and host-step's ready, host and identity files, with root files as real copies.
  - There both files pass (76/0 and 22/0), and both tests passed 3 times each at load average 43.
  - live `🚦️ready/🟦️.ts` is bd3cf9a6987b, the unchanged base of my chain, so the stepOverdue logic is intact.
  - Both are wall-clock tests; the sibling is rerunning them on its renamed clone.
- Confirmed by the sibling in the window clone with c58a8e8d3256 at load 40–53: ready tests 76/0 and step-overdue 22/0, three times each, the same as the baseline. 1(a) and step-overdue were load in the earlier run; no bisect needed.

### Ready module rebased onto live 75b245c4c862 (2026-12-22)

g1-m21 moved the ready module under my chain twice: 80054c82e78b at 23:20, then 75b245c4c862 at 23:23. Its change defers a stage's launch until its predecessors have a durable completion, and drops the re-judging of an adopted stage that ended on its own. The 3-way merge had 6 conflicts; work in `scratchpad/ready-rebase/`.

| # | Where | Resolution |
|---|---|---|
| 1 | Run-result type | My door field plus live's `launchDeferred` |
| 2 | Degraded block | My blocker report with the cause, plus live's launch wait |
| 3 | Stage decision | My green-heal wrapper over live's decision arguments |
| 4 | After a run | My `healEnded` plus live's launch-deferred continue |
| 5 | Stage that ended on its own | Live's rule (timing, then continue), with my cause in the timing and `healEnded` |
| 6 | Stage cause | My cause computation, without the foreign guard |

Rows for the window:
- `🚦️ready/🟦️.ts` 75b245c4c862 → eed9836b42b8 (`ready-rebase/resolved.ts`)
- new: `🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts` 7552e224137a → aba6cc6a6bdd. g1-m21's oracle compared timing rows exactly; a non-ok row now carries `cause` by design. The test compares the row without `cause` and asserts the cause is present exactly when the outcome is not ok.

Results in a copy of the sibling's window clone:

| Test file | Pass | Fail |
|---|---|---|
| ready tests | 76 | 0 |
| step-overdue | 22 | 0 |
| degraded loop | 7 | 0 |
| stage-completion | 11 | 0 |

Across the 44 loop test files, 36 are clean. The other 8:
- 4 fail on environment in the copy (Python, psutil, sandbox depth, a helper file);
- dependency-capacity and refresh fail identically with my previous 22dc4f28ae75;
- first-ready 6/1 and failure-log 11/2 fail identically on a pure live clone with live's module. That is g1-m21's own contradiction (adopted failure recorded or not), filed as g1-server-1229 and left to its owner or the coordinator.

## Resume state (2026-12-22 01:46 CET, halted on the coordinator's order before a Claude Code restart)

Nothing is landing or running: no background jobs, no landing in progress. The live tree holds only set 40 from this round; everything else is waiting for the window.

### Done, ready for the window (order: my 39 → the sibling's set → role-state → service-verb → host-step → item 9)
- `/private/tmp/claude-501/s/894398857286/scratchpad/final/manifest.json`: 39 batches, rebased at 15:00. The `🚦️ready/🟦️.ts` chain end is now replaced by the rebase row below.
- `/private/tmp/claude-501/s/894398857286/scratchpad/role-state/manifest.json`: 28 files.
- `/private/tmp/claude-501/s/894398857286/scratchpad/service-verb/manifest.json`: 17 files.
- `/private/tmp/claude-501/s/894398857286/scratchpad/host-step/manifest.json`: 37 files. The README is dropped and rides with the sibling's item 2 (a800377eee7c). The ready-test row is b5b1501010db → c58a8e8d3256.
- Ready rebase rows, sent to the sibling:
  - `🚦️ready/🟦️.ts` 75b245c4c862 → eed9836b42b8 (`/private/tmp/claude-501/s/894398857286/scratchpad/ready-rebase/resolved.ts`);
  - `🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts` 7552e224137a → aba6cc6a6bdd (`/private/tmp/claude-501/s/894398857286/scratchpad/ready-rebase/stage-completion.resolved.ts`).
- Fast follow, landing before the sibling's item 10: `/private/tmp/claude-501/s/894398857286/scratchpad/fsmonitor/manifest.json` (269 files, g1-server-1223), sources in `/private/tmp/claude-501/s/894398857286/scratchpad/final/g`.
- Tools:
  - `/private/tmp/claude-501/s/894398857286/scratchpad/landing/check.py` reads only and is the only tool for checks;
  - `/private/tmp/claude-501/s/894398857286/scratchpad/landing/land.py` only writes and refuses any "dry" option;
  - `/private/tmp/claude-501/s/894398857286/scratchpad/landing/tests/no-dry-writes.py` passes 12/12.

### Open
- Waiting on the sibling or the coordinator for the window. After it installs:
  - the per-machine grant list from the `service` verb;
  - the offload proof on three ready workers;
  - m18 back via `restart-ready`.
- After the fast follow: the fsmonitor census on all workers (dry run, then the real collect), with counts before and after.
- g1-server-1229: g1-m21's contradiction on adopted stage failures. It needs a rule from the coordinator; then the loop and tests get aligned.
- An unreviewed side-agent result: the serve-current-tree predicate (task aa6c5148565675445; its report is in that task's output).
- Ticket end:
  - add round 11 to `summary.md`;
  - delete `🗑️generated` and tool outputs;
  - delete the clones;
  - `ticket_reopen` then `ticket_close` with the full file list.

### Clones and work folders (scratchpad; delete at ticket end)
- `/private/tmp/claude-501/s/894398857286/scratchpad/final/b`: old base.
- `/private/tmp/claude-501/s/894398857286/scratchpad/final/r`: work clone.
- `/private/tmp/claude-501/s/894398857286/scratchpad/final/w`: live plus my 39.
- `/private/tmp/claude-501/s/894398857286/scratchpad/final/g`: the fsmonitor build.
- `/private/tmp/claude-501/s/894398857286/scratchpad/ready-rebase/wc`: a copy of the sibling's window clone with the rebased ready module.
- Rollback copies: `/private/tmp/claude-501/s/894398857286/scratchpad/landing/rollback/`.

### Blockers this period
g1-server-1205, 1206, 1207, 1208, 1210, 1211, 1217, 1223, 1224, 1226 and 1229.

## After the restart (2026-12-22)

- **New window failure `⚙️operations/🧪️tests/🗜️runtime/🟦️.ts` (b 3/0, w 1/2, deterministic):** caused by my service-verb set.
  - During the halt, live regenerated the compact catalogue `⚙️operations/🗜️runtime/🔣️.json` (d475d2166b30 → 29a292d826c3).
  - Fix: regenerated with the current generator over my catalog 9e7863499f60. The same generator over live reproduces 29a292d826c3.
  - Row: base 29a292d826c3 → edc2bebd4e35 (`service-verb/regen/runtime.json`, generator `service-verb/regen/gen.ts`). Test 3/0. The previous manifest is kept as `service-verb/manifest.before-runtime-regen.json`.
- **Drift recheck (check.py) against live:** 4 rows of my final set have bases that live moved past:
  - promoter: d6d2da2ebb38, 20:20;
  - trampoline: bcb3bf3541a6, 23:15;
  - remote-operation worker: 3de6b607e801, 20:30;
  - remote-execution worker: a5951fe3824b, 19:52, byte-equal to my 10:23 snapshot.

  3-way merges are in `scratchpad/drift-0122/<i>/{base,mine,live,w,merged}`. Only the promoter had a conflict (imports), resolved as live's 4 imports plus my renamed authorizer import. All merges pass strict parse.
  - Every other drift that check.py reports in role-state, service-verb and host-step is the expected chain: their bases are the outputs of earlier window sets, and none moved in live since the window baseline b.
- **The serve-current-tree predicate:** not a fast-follow item. All 22 files are already in the window as batches `serve-predicate 1–5`, 19 of them byte-identical to the side agent's rows, 3 evolved by later batches. The parts that needed Rust came in `r1-serve`. The resume note's "unreviewed" was wrong.
- **Drift rows** (`scratchpad/drift-0122/rows.json`, one batch; every base matches live; sent to the sibling):

  | File | Live base | New |
  |---|---|---|
  | promoter | d6d2da2ebb38 | 2ea5bbc60a51 |
  | trampoline | bcb3bf3541a6 | 659f01e63afd |
  | remote-operation worker | 3de6b607e801 | 5632f64c9ee4 |
  | remote-execution worker | a5951fe3824b | 376b6a761026 |

  The 54 affected test files ran in a copy of the window clone: 45 clean with the merged rows against 42 with the window's old rows.
  - Three files pass only with the merged rows: worker main, promoter retained, trampoline dependency-origin. Each is live's own test for live's change.
  - The other 9 files with failures fail identically both ways.
  - No file is worse.
  - The sibling's own trampoline row must be rebased onto 659f01e63afd.
- **Role-state healer rows (sibling's question):**
  - Over all my sets, check.py finds 9 paths whose first base is not live. One is `ready/🟦️.ts`, covered by eed9836b42b8. The other 8 are role-state's healer files.
  - Those 8 bases come from the sibling's next-install clone, which held live (12-20 16:38–16:39, by g1-server) plus the sibling's item 9 healer change (consent-pending, start-hung, start-hang-limit).
  - Every line only live has is the pre-change form of a line the base changed, so my rows already contain live's content. No rebase is needed.
  - The rows also carry item 9's healer change, so they must land in the same window as item 9.
  - Evidence: `scratchpad/drift-0122/healer/<0..7>/{base,mine,live}`.

### Fast-follow items, started 2026-12-22 (coordinator's order; the sibling had started none)

One Sonnet helper per item, each in its own guarded clone built with `make-clone.sh`. No cargo until the sibling frees the slot. The resource gate: start nothing new below 25 GB free disk or below 30% free memory. The common rules are in `scratchpad/ff/common.md`.

| Item | Work | Clone | Deliverables | Report |
|---|---|---|---|---|
| Lock step | identity fence, per-scope seal and resume, parallel installers, real progress total, no-progress bound | `/private/tmp/claude-501/ffl` | `scratchpad/ff/lock/` | `lock-step-fast-follow.md` |
| Sidecar restarts | start the new one, hand over, drain the old; restart only by import closure; a failed start keeps the old one | `/private/tmp/claude-501/ffs` | `scratchpad/ff/sidecar/` | `sidecar-start-then-drain.md` |
| Compile gate | on compile-health: blocker for the publishing origin, deduplicated, closed when fixed; the 12-21 14:31 incident as a vector | `/private/tmp/claude-501/ffc` | `scratchpad/ff/compile-gate/` | `compile-gate-blocker.md` |

### Durable copy, made because tmp_cleaner prunes /private/tmp

`~/.local/share/semio/round11/` (17 MB) holds:
- `manifests/` with the final, role-state, service-verb, host-step, fsmonitor, drift-0122 and worker-status-program manifests. Their `src` points into `srcs/`, named `<new-sha>.<ext>`; all 565 rows were sha-checked.
- The landing tools: `check.py`, `land.py`, `imp.ts`, `strict/` and `tests/`.
- `rebase/`: the ready rebase sources and the healer evidence.
- `common.md`.

The fast-follow deliverables get copied there when the helpers finish.

### Service-verb rebased onto live 03:28 (2026-12-22)

Live moved under the set at 03:28, through puts by g1-m11 on top of m01's 03:11 change. Rows: `scratchpad/sv-rebase/rows.json`, durable copy `~/.local/share/semio/round11/manifests/service-verb-0322.json`.

| File | Live | New |
|---|---|---|
| build-surface | 6b7095a33ed6 | 84fb7c45e2a1 |
| catalog | c2d9acadd09c | fca0db7d3e5a |
| help fixture | b3ea5f64a90d | 18f6f74f5742 |
| compact runtime | c2f70d442403 | 6dcad750fceb |
| help runtime | a6c5c296af91 | a2b243d58e10 |

- The first three are clean 3-way merges. Both runtime files are regenerated with their own generators (`catalogueRuntimeTextV1`, `helpRuntimeTextV1`) by `sv-rebase/gen.ts`.
- Tests: runtime, help-runtime, help-offline, mesh and build-surface pass. help-snapshot, the main suite, requires and requirements fail identically with live's own files; the sibling lists them as pre-existing.
- The help failures have one root: `cache gc` uses the flag `--within`, which the catalogue never defines. A live defect, reported to the sibling.
- **Sibling's follow-up:**
  - It defined `--within` in the catalogue: value required, valueName `seconds`, operations `cache`, EN/DE text. This fixes g1-server-1235, which also broke the build of `semio-framework-repo-cli-help-data`. The flag came in through g1-m03's base-less put at 12-21 14:32:21.
  - New catalog fa42a7e61680, runtime cad28ec29431, help runtime 9176209205fc.
  - My mistake: the help fixture `⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json` is generated (`helpSnapshotTextV1`), not hand-written. My 3-way merge of it dropped run-record and test-file `--subtree`. The sibling regenerated it (8a5212663c36), and the freeze now runs all three generators.
  - Result in w: help-snapshot 4/0, operations main 18/5.

### Live repo-cli compile gaps (2026-12-22, coordinator's order)

16 errors in `semio-framework-repo-cli` (from the sibling's `cli-check-0730.log`). Tools: `scratchpad/cli-fix/hist.py` reads puts from the journal (read-only); `gread.py` reads files through the gate; `handland.py` lands with a base check, a rollback copy in `~/.local/share/semio/round11/handland/` and a row in `live-compile-gaps-ledger.md`.

- **Parking** (5 errors):
  - g1-m03 published ledger and door on 12-21 at 15:00, but never the parking module.
  - Hand-landed m03's current copy (85c820ad28e8, unchanged since 12-21 04:50) at 04:36:34, base 50d690a94e1b. g1-server published it at 04:36:36, and it stuck.
- **Groups B–G** (run-record handler, capacity diagnostic, current_plan, `is_install`, `heal_installation`, `exact_file`, exec arity):
  - g1-m01 published its own fixes to live at 04:41–04:43, so nothing was taken from g1-m03, which holds a different, larger design.
  - Two test fixtures of m01 were not yet published (`⏩️before-mesh/🔣️.json`, `exact-file.json`); recheck at 05:13.
  - Helper analysis: `scratchpad/cli-fix/groups.md`.
- The sibling is to recheck on a fresh resync of b.
- **Guarding the fix:**
  - Blocker g1-server-1238 is filed for g1-m03's agent: merge its design onto m01's versions before publishing.
  - m03's design (read 04:35–04:39) is saved: 18 files in `~/.local/share/semio/unpublished-edits-2026-12-22/g1-m03-design-0435/`. Its worktree now holds m01's versions.
  - m01's 15 fixed paths are kept in `~/.local/share/semio/round11/m01-fix/`.
  - `scratchpad/cli-fix/guard.py` has run since 04:52:08, for at most 10 h, over those paths plus the parking module. It accepts based edits and restores the fix after a base-less put, with a ledger row. Stop it after the window's install.

### Fast-follow results (2026-12-22)

- **Compile gate** (`ff/compile-gate/`, report `compile-gate-blocker.md`, 4 batches):
  - Every base matches live.
  - Its edit of `🚦️ready/🟦️.ts` is rebased onto my window version (eed9836b42b8 → 870fd2def222, `ff/compile-gate/rebase/merged.ts`).
- **Sidecar start-then-drain** (`ff/sidecar/`, report `sidecar-start-then-drain.md`, 4 batches, the last cargo-pending):
  - It conflicts with the window in agent, metrics test and ready.
  - The helper is rebasing them onto the window and gate versions, keeping both designs (role-state record plus start-then-drain), into `ff/sidecar/manifest.window.json`.
- **Lock step** (`ff/lock/`, report `lock-step-fast-follow.md`, 2 batches):
  - `--all` went from aborting at 1800 s to 155 s on a clone. Both window cases are fixed: the scope error, and the detection of missing Cargo entries; the `cargo update` itself is cargo-pending.
  - Two rows overlap fsmonitor (incremental 🧪️tests `🐍️.py` and `🟦️.ts`). Rebased onto fsmonitor's versions with clean merges in `ff/lock/manifest.after-fsmonitor.json`.
  - Durable copies of all three sets are in `~/.local/share/semio/round11/manifests/`.
- **05:13:** m01's two fixtures reached live by themselves (c5ae5fabfe82, 5a3b8bfbe5c2).
- **05:23:** the open-ready test is still the old 94610d289198 on live and on m01. Left to m01 by the coordinator's decision; ask again after the window's install if m01 is quiet and it is still red (g1-server-1239).
- **Guard:** no event since 04:52.
- **Sidecar rebased** (`ff/sidecar/manifest.window.json`, durable `manifests/sidecar-after-gate.json`):

  | File | Base | New |
  |---|---|---|
  | agent | 31d3f5d98f8d | 60b7bac9af74 |
  | ready | 870fd2def222 | 4e9effeb3779 |
  | metrics test | 849d23da1f90 | b1e0bf9d7adb |

  Both designs are kept: the successor holds its role decisions and writes them on takeover.
  - Ready main suite in my window copy at load around 40: with the sidecar's ready version, 2 runs had 1 failure each, a different process-adoption test each time. With the gate-only version, 2 runs were clean. Three more runs are pending to decide between load and a real effect.
- **Lock step plus item 7** (`ff/lock/manifest.with-item7.json`, durable `manifests/lock-step-with-item7.json`, 3 batches, 65 rows):
  - Two item 7 deletions are normalized to `removed`.
  - Expected drift only on the two incremental test rows that follow fsmonitor.
  - The check now covers removed dependencies, unreachable rows, versions and dead lock files: 7998 of cargo's predicted changes found, 363 not. Registry version choice and optional features toggled by a feature change stay with cargo, so the lock step runs on every lock workspace.
  - Gap found in item 7: 51 lock files of undeclared workspaces; the merged command covers them.
- **Final drift recheck** (`landing-final.json`, 461 rows, 05:44): answered "ok".
  - 0 bases drifted and 0 source mismatches.
  - All my rows are present with my expected new, except the sibling's documented regenerations of the four catalogue rows and its adoption versions of the two 🥾️entry rows. Those adoption versions keep every line my set added.

### Install deadlock after the landing: Stage 1 loader needs a variable old launchers don't set (2026-12-22)

- **Symptom:** since the landing at 05:45:02, every promotion run from the installed native falls back to the stored trampoline 3b97a84e6320 with `implementation-image-required`. This hits the self-reinstall and every `repo test-file`. The sibling stopped the install.
- **Cause:** my captured loader (`📥️source/🔏️closure/🍞️bun/🟦️.ts`, 659d90a0ab83) reads contents from `SEMIO_CONTENTS_DIRECTORY`.
  - Every new launcher sets it: promotion canary and self-check, `📥️execution`, the closure execute path, `runSealedDoorV1`, the resident pool and test-rust.
  - Pre-landing launchers never do. It does not heal by itself, because the install needs promoted-from-live code.
- **Fix** (`scratchpad/loader-fix/manifest.json`, durable `manifests/loader-default-store.json`):
  - When the variable is unset, the loader reads from `join(snapshot root, sealed cacheDirectory)`, where the promoter stores the contents. The variable only overrides for isolated stores.
  - Row: 659d90a0ab83 → 5301d1a8918c, plus a new vector test `🚚️launch/🧪️tests/🏠️default-store/` (JSON, Python model, test).
  - The test passes 2/0 and fails 0/2 on the old loader; the launch test passes 3/0.
  - Waiting for the coordinator's OK to land outside the window.
- **Sidecar check:** 5 runs of the ready main suite with the sidecar's ready version gave 75/1, 75/1, 76/0, 75/1, 75/1; the gate-only version gave 2 clean runs, all at load around 40. This is a likely real flakiness increase; check before the fast follow lands.
- **Outcome of the loader fix:**
  - The sibling landed its own equivalent fix at 05:54:59 (`🍞️bun/🟦️.ts` 659d90a0ab83 → 08fe2ce0dbcb): the contents dir falls back to `join(value.root, contentStorePolicy.store)`. State `store` equals sealed `cacheDirectory`. My row was not landed, because the base check refused it on the drift.
  - My vector test passes 2/0 against the live fix and fails on 659d90a0ab83. Its 3 files are offered to the sibling for the permanent "previous generation's launcher can start this one" check.
  - Follow-ups:
    - pin `store` and `cacheDirectory` to one source;
    - a refusal text that names the module, the variable and the expected directory.

### g1-m03's add-less burst broke repo and the capture (2026-12-22 05:59–06:10)

- **What happened:** g1-m03 published 75 changed files with bases between 05:59:48 and 06:01:06, but none of the 25 new files they import. `repo` failed on the hub (watchdog → `🔖️identity/🐧️linux`, sampling → `🎛️controllers`), and so did the capture (warden 🔁️loop → `📓️alarms`).
- **The repair:**
  - Reverted the 5 runtime importers to their bases from the store blobs (06:08:33, 06:09:21), so the gate ran again.
  - Fetched the 25 new files from m03 through the gate. They are closed over their imports and pass strict parse. Landed them with base absent (06:10:27–06:10:36).
  - Re-applied m03's 5 versions (06:10:28).
  - Result: 0 unresolved relative imports across m03's recent files; repo works.
- **Tooling:** `handland.py` now creates missing directories. A crash on a new directory had let the re-apply run early for about 10 s.
- **Blocker:** filed for the replica (publishes changes, not additions).
- **Loader equivalence (coordinator's question):** the sibling's `contentStorePolicy.store` and my sealed `cacheDirectory` are always equal; `🏛️sealed/🌳️state/🟦️.test.ts:92` already pins `store` to `sealedPolicy.cacheDirectory`. Only my 3 vector-test files remain to land.
- **Vector test landed** (06:11:24, base absent): `🚚️launch/🧪️tests/🏠️default-store/` (`🔣️.json` c53c70f1ecc9, `🐍️.py` 1535f106af6a, `🟦️.ts` b6b95ca1e776).
- **Pre-capture check** (`scratchpad/precapture/closure-check.py` with `policy.json`, durable copies in `~/.local/share/semio/round11/`):
  - Read-only; follows the TS closure from the 9 sealed kernel entries. 4581 files in 4.8 s, 0 unresolved on live. Four generated-text specifiers are exempted with EN/DE reasons.
  - It covers today's gaps.
  - Rust `mod`/`#[path]` is left to compile-health, because a naive Rust scan gave 131 false positives.
  - Given to the sibling for its capture loop; it goes into the compile-gate fast follow.
- **Running:** a helper is listing m03's unpublished new files that live or m03's importers already reference (`scratchpad/m03-new/`).

### 2026-12-22 06:20–07:10: worker recovery, m03 pre-landing, launcher fix

- **Worker recovery:** report in `worker-recovery-0622.md`.
  - m16 and m01 are in the consent wait; m06's store is not mounted; m12's Go launcher refuses its own node_modules link.
  - No gate verb can fix any of them; the user steps were given to the coordinator. m10 and m22 are only watched.
  - node_modules link shapes: m04 is 65 bytes and m12 89 bytes; m01, m05 and m09 gave no answer; the rest are 76 bytes. The sibling's rollout holds back m04, m12, m01, m05 and m09.
- **m03 pre-landing:** 25 new files that files on live already reference, re-read fresh and landed at 06:57:45. The run-record set (active, failure_scan, launch, owner, receipt.rs) was landed after verifying that m03's published run-record/🦀️.rs (base m01's) declares them. Published 25 of 25; the sibling runs the compile check.
  - The m01-fix guard was restarted at 06:58 with refreshed expectations.
- **Plain-mod scan:** `scratchpad/precapture/rust-mods.py` (durable copy in round11) handles stacked and spaced attributes. Its only real gap is 💻️os 🌉️mcp/🎥️view live and session (g1-m14, blocker g1-server-1246).
- **Launcher fix (c)**, landed at 07:09:40, published 10 of 10:
  - The fleet entry's boot programs pass an unusable namespace; the declaration is in `🚀️launcher/🥾️fleet-entry/`, and the registry stays at contract 1.
  - Go suite 139/1 → 185/1; new permanent pre-landing check `🧪️tests/🕰️installed-launcher`, under which the hub seed 973aec85439e, the native fb1d489bee6b and an old Go build all accept the tree.
  - g1-server-1245 has the notice for m12's agent. Manifest copy: `manifests/launcher-fleet-entry.json`.
- **Rule for install A:** a change older consumers refuse (for example a contract bump) needs a staged rollout, never one landing.
- **Track 1 / track 2 (07:25–07:35):** I landed 3 of m03's continuation files at 07:25 (readiness observation `unanswered`, readiness schema `WorkerReadPolicy.unansweredFault`, dashboard fleet store `read_parallel_within`); they hold.
  - Live then still failed on `run_record::first_failure`, so the sibling's track 2 reverted m03's wave in the native closure (32 files, 07:31–07:35; `~/.local/share/semio/next-install/window/m03-wave-revert-live.json`).
  - m03's work comes back after the capture as one compiled set: the 46-file list `scratchpad/cli-fix/m03-wave-diff.json`, plus the test-rust command and its APIs.
- **Guard incident:** my m01-fix guard restored m03's run-record schema at 07:33:12 against the sibling's revert. The revert's put was not yet in the journal, so the guard took it for base-less. The guard is stopped.
  - `guard.py` now acts only on a published put whose content equals the change (a based put or the hub's own put counts as a real edit); an unattributed change is left alone.
  - It stays off until the capture.

### 2026-12-22 08:15–08:45: capture be2ef157, native inputs, m02

- **Native inputs not recorded for be2ef157:** the recorder reads build-script stdout at `<unit>/output`, while cargo 1.99 with `CARGO_BUILD_BUILD_DIR` writes `<unit>/run/stdout` (all 18 units in lane p65caed). The producer swallowed the error.
  - A fix plus post-hoc recording is being built by a helper (`scratchpad/native-inputs/`).
  - Evidence copies are kept in `~/.local/share/semio/round11/evidence/` (`lane-p65caed`, `root-94529badc403`).
- **Promotion (corrected):** `promoted.json` starts no compile. Workers compile because their installed repo no longer matches the checkout. Adoption (`adoptPromotedNativeForWorkerV1`) considers only promoted records whose recorded inputs match the worker's tree.
- **m02:**
  - The journal fault is on m02 only (local state, not from our landings); the rule "set a bad line aside with a notice" is on the install B list.
  - The replica is slow, not holding: 344 of 686 heads since 06:00 are not applied, a lag that starts at 06:36. One loop turn took 997 s, of which 985 s were publish.
  - The likely cause is the whole-history `git log` in `committed_paths`, fixed by item 10 (b). m02 stays out of the rollout.
- **m14:** native cancelled after 4430 s (repo-cli compile too long).
- **m20:** failure from the 07:31–07:35 revert window.

### 2026-12-22 ~09:00: restart hangs and the native-inputs result

- **Restart hangs:** the two-signer hypothesis does not separate them. m16 also hangs with the cached bun.
  - Every hung machine first logs "the service shell cannot list the cache images folder" (/bin/sh, the LaunchAgent program, is refused under ~/Documents).
  - Restarts inside a living service shell succeed; hangs follow a launchd relaunch of the job (m17: daemon Killed: 9, unit runs=24, lastExitCode 137).
  - The cure is the host step: SemioFleetHost as the stable responsible process, plus one grant. It is not present on m17 yet.
  - The coordinator's step 2 (throwaway certificates and TCC test) needs the user's explicit OK, because it changes the keychain, launch agents and privacy prompts.
- **Native inputs:** fix ready (`scratchpad/native-inputs/manifest.json`, 10 files, bases = live); tests native-inputs 5/5, post-hoc 2/2, release 7/2 unchanged.
  - The post-hoc record for be2ef157 is verified (observation, binary and source digests, 8326 files).
  - Adoption still needs a supported function that adds release members to an already published record.
  - Evidence: `round11/evidence/lane-qf9dfa6` (the real release lane), `lane-p65caed` (preflight), `root-94529badc403`, `posthoc-be2ef157`.
- **Cold or warm:** the gate's restart-replica, adopt and rebaseline all use `kickstart -k`, so they are cold.
  - Yesterday's adopts and m18's today were cold and fine with /bin/sh and no host; m17's 08:25 cold start hung. So cold is necessary but not sufficient: the per-machine grant of the service shell decides.
  - boot.sh survives a killed child.
  - Install A: warm restarts on macOS. The host stage `fleet-host` plus one Allow per machine is the cure.

### 2026-12-22 09:39: readiness hold landed

- **Landed** (published 5/5): `🚦️ready/🟦️.ts` eed9836b42b8 → ed6b3828c3da and `🚦️ready/🧬️schema/🔣️.json` a5588bbb15c4 → 5c7856352353 (Policy `held`: fleet-host, worker-status, native; refusal `stage-held`, EN/DE, 5-min recheck), plus `🧪️tests/✋️held-stages` (7/0, Python oracle). Existing suites unchanged.
- **Why:** both observed daemon freezes coincided with these stages starting newly signed processes. m17 froze at native start, the same second it installed own generation c2be21ec; m21 froze within ~1 min of worker-status starting a new host-first service. m11 survived two generation installs, so a race is likely.
- **Watch:** `scratchpad/cli-fix/watch-hold.py` runs for 75 min over the nine healthy workers.
- **Next:**
  - a per-origin release list as a second set;
  - the host set (`manifests/host-probe-installA.json`) as its own step after install A, per machine with the user present;
  - the user checklist.
- **Correction (10:0x):** boot.sh exits with its child's code when the child ran ≥20 s and ended with anything but 75 (`🥾️entry/🐚️.sh` ~131: `… || [ "$elapsed" -ge 20 ]; then exit "$rc"`).
  - So m17's 08:25 restart was cold after all: watchdog kill (137), shell exit, launchd relaunch, and the new /bin/sh without its grant.
  - Rule for install A: boot.sh never exits because of a child; it restarts in place.
- **11:0x, native-inputs fix in install A:** the sibling applied it to ~/.ff after checking all 10 rows (base = live, src = new). There, bun passes 7/7 and both oracles exit 0. Record: `next-install/item10-rebase/native-inputs-applied.json`. Manifest: `~/.local/share/semio/round11/manifests/native-inputs-installA.json`.
- **11:21:22, heal brake batch 1 landed** (published 9/9; bun 4/0 and the oracle on live).
  - New: `🏗️build/✋️holds/` (`🔣️holds.json`, schema, module, tests).
  - Edited: `🛰️sidecar/🟦️.ts` cf31153105aa, `🚦️ready/🟦️.ts` 54011de73798 and `🗂️suites/🔣️.json` 9508588264b9.
  - Held origins get `SEMIO_REPO_SELF_REINSTALL=off` (with marker `_HELD`) at role launch and at stage spawn. It takes effect at install A's takeover.
  - Batch 2 (Rust `route()` Held route, unbounded snapshot keyed by contracts, 2 new cargo deps) is for install A: `~/.local/share/semio/round11/manifests/heal-hold-batch2-installA.json`.
  - Caveat: every landing in the sidecar/readiness closure re-runs repo-mcp, an explicit install, on each worker.
- **11:42:16:** the stray ADB key pair (`--help`, `--help.pub`, put by g1-m03 at 05:55) was deleted. Rollback copies are 0600 in `~/.local/share/semio/round11/handland/stray-key-0555/`; blocker g1-server-1249.
- **13:19:46, contract-fit set 1 landed** (published 18/18; fit test 9/0 on live).
  - Workers no longer compile the CLI: they fit, adopt a green release, wait while ready, or do a first install.
  - Seven fit contracts.
  - Workers are excluded from green-heal.
  - A CLI release is no longer tied to daemon promotion.
  - Manifest: `scratchpad/contract-fit/manifest.json`; report: `contract-fit/report.md`.
  - Rollback: `land.py rollback 1 --manifest=…`.
- **15:3x, from the sibling:** m08 and m13 run receive-only on a stale rebaseline.
  - The Rust `rebaseline_active()` ignores `resynced.json`, while the JS twin honours it; fixed in install A. Until then their backlogs cannot publish, so the m08 put watcher stays quiet. m13 is also unsealed.
  - be2ef157 was withdrawn at 15:3x.
  - m18 and m20 switch back warm to fb1d489b after their dwell.
- **Readiness-set landing (per-machine stage release, stall fix, serving fix):** tonight, on the sibling's signal that every reachable worker has adopted install A's CLI release (or decided to wait) and has kept beating for 10 min.
  - Expected between 22:00 and 23:30; at the latest 05:30, otherwise after the promotion's dwell.
  - Conditions:
    - one base-checked chain;
    - install A's release still fits;
    - every stage stays held (`released` empty);
    - 15 min watch with rollback.
  - Healer consent fix: cut-off 18:30 to ride along in install A.
- **Healer consent fix, applied by the sibling to ~/.ff** (rides along in install A):
  - 15 files under `🚑️healer/`, all bases = ~/.ff = live; record `item10-rebase/healer-consent-applied.json`; manifest `~/.local/share/semio/round11/manifests/healer-consent-installA.json`.
  - Tests in ~/.ff: healer 37/0 and loop 15/0, both oracles exit 0.
  - At install A's takeover the healer is retired and started fresh, because its entry file `🚑️healer/🟨️.mjs` changes. From then on it self-reloads.
- **18:43:15, readiness set landed** (stage release + stall fix, 19 paths, published by 18:44:18; manifest `scratchpad/stage-release/manifest.json`).
  - Before it, 31 missing halves were created in live (exclusive create, hash-checked from m10 and m15; `scratchpad/halves/plan-1.json`, `plan-2.json`), bringing the kernel closure to 0.
  - A first attempt at 18:39 was auto-rolled-back: the import check failed because the snapshot thread module dereferenced `parentPort!` at load. It is now `parentPort?.on`.
  - The 15-min watch passed:
    - 8 workers on new code with all stages held (m02, m07, m08, m11, m13, m14, m21, m22);
    - 6 pending sync (m10, m15, m16, m17, m18, m20);
    - no snapshot fallback;
    - no lasting not-ready.
  - m17 runs a native stage its old role started at 18:13; the new role adopts it (known gap, install B).
- **Landing rule (from 19:1x):** the coordinator's script places missing new files on live every 10 min. Around any landing of mine, `touch /private/tmp/claude-501/s/746045925802/scratchpad/HOLD` before and `rm` it after the watch.
- **Serving-fix rebase note (from fleet-memory):** after their batch 2 lands, `🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts` in the serving fix must carry `value:"1536"` instead of `value:"2304"` (one occurrence), and its base sha must be refreshed. If the serving fix lands first, fleet-memory applies the line instead.
- **Host-probe set rebase:** rebase onto the why-not-ready files that install A brings at 07:00, not onto today's live.
  - fleet-ready's package A was merged into install A. Planned versions are in `~/.local/share/semio/readiness-causes/a-on-install-a/files` (🦀️.rs 66eb55337321 may still change after the Rust tests).
  - After 07:00, compare with live before rebasing.
  - fleet-ready landed its packages C (🚀️offload/🛰️remote-operation) at 19:30:55 and B (🛤️native/🗑️unit-hashes) at 19:33:42.
- **New schedule (19:5x):**
  - install A lands at 10:00: go/no-go 08:30, capture ~10:35, trial 13:00, promotion ~13:30;
  - no landings until 09:30 except install A itself;
  - scans and lost passes continue overnight, m01's save first for the 08:30 check;
  - the night report at 07:00 comes from `scratchpad/cli-fix/night-report.py` (10-min samples, then 20 min of serving share).
