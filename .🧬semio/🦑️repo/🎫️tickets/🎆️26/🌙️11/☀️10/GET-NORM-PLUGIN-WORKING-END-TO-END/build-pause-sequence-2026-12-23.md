# ⏸️ Build pause: the sequence (23 December)

From the repository root. `T` is the ticket folder, `B` the bun binary:

```sh
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END)"
B=$(ls -d ~/Library/Caches/semio/runtimes/bun/90987a*/bun)
```

A step that fails stops the sequence. Times are measured where a number stands; the others were not measured.

| # | Command | Expected | Time |
|---|---|---|---|
| 0 | coordinator: `norm-queue.sh` ended, EN 1998's test ended | no `cargo test/build` alive (`--go` and `install-a.sh` refuse otherwise) | - |
| 1 | `df -g /System/Volumes/Data` | at least 18 GiB free, or `install-a.sh` refuses; free by deleting `~/typecheck-a` and the rehearsal trees under the scratchpad | - |
| 2 | `"$B" "$T/lane-drop-norm.ts" p871e8 en1996 --go` then the same with `en1995` | norm outputs leave the lane; the lane stays | not measured |
| 3 | `"$B" "$T/typecheck-a.ts"`, then `rm -rf ~/typecheck-a` | 0 new TypeScript errors, check finishes | not measured |
| 4 | `/usr/bin/python3 -I -B "$T/sync-damage-check.py"` | `findings 0` | 4 s |
| 5 | final rehearsal `"$B" "$T/build-pause.ts"` (books itself) | last line `all N steps rehearsed`, `after-hashes: ... 0 differ`, `undo of all steps: 0 files differ from live` | file steps 30 s, plus the wait for 900 MB |
| 6 | `sh "$T/install-a.sh" --go` | patches of group A, release build, custody probe, install, probe again; a failed probe installs nothing and undoes the patches | one release build, not measured |
| 7 | `sh "$T/post-install-partition-check.sh" "<absolute path of the new binary>"` (`~/.local/share/semio/repo/g/<generation>/repo`) | exit 0, five `PASS` lines; any `FAIL` stops | about 4 min (afda) |
| 8 | `/usr/bin/python3 -I -B "$T/sync-damage-check.py"` | `findings 0` | 4 s |
| 9 | `"$B" "$T/build-pause.ts" --go --group=b` | rehearses, applies, compares the after-hashes, generates the schema index and checks it, twins and their check, damage check, comparison, new freeze; last line `all N steps applied` | file steps 30 s; schema generate 163 s, index check 140 s, twins and check 12 s; freeze not measured |
| 10 | `"$B" "$T/build-pause.ts" --verify` | `0 differ` (step 9 did it already; repeat if time passed) | seconds |
| 11 | `sh "$T/norm-queue.sh" "$T/norm-queue-after-pause.txt"` | 17 runs, two at a time | the norm runs |

`repo schema check` (the invariants) fails in live today and after the pause alike: 16,377 findings before, 15,494 after on the rehearsed tree; only `schema-export-id-duplicate` (+4) and `schema-export-incomplete` (+2) grow. It is not a step.

## Going back

- **Group B and A patches:** `"$B" "$T/build-pause.ts" --undo=all --run=<run folder>` (the folder is printed as `run folder` and listed in `~/build-pause/runs.txt`). Complete **until step 9 reaches `schema-generate`**. From there on, commands rewrite files the patches wrote and write new generated files; the undo then refuses those steps and names the files. After that point only fixes forward.
- **The binary:** `sh "$T/install-a.sh" --back` puts the kept binary back at any time, also after step 9.
- **Replica damage:** `"$B" "$T/build-pause.ts" --verify` lists every file that is not what the pause wrote, with both hashes; `--verify --repair` writes the expected content back only where the replica recorded the path and the live content is neither the old nor the expected one.

## Changes of 23 December, afternoon

- `cargo-grant-callers.patch` is the first group A step: it adapts three callers to the host-capacity change that arrived from another machine.
- `queue-fields.patch` and `red-fixes.patch` are left out; see `protocol-change-install-2026-12-23.md`.

## Limits

- The comparison covers every file a step wrote or listed as touched. Files a command step creates anew are not covered, and what a command step rewrites is taken over unless the replica recorded the path meanwhile.
- `markers` stays a manual step; its open decisions are in `marker-decisions-per-norm-2026-12-23.md`.

## End state of the pause (23 December, 14:50)

In live:
- Group A, run `~/build-pause/20261223124659`, with `cargo-grant-callers` and `launcher-workspaces-runtime-root`.
- Installed `repo` binary: generation `03b733c65505`; custody probe passed on the built and the installed binary; post-install lines 1 to 3 passed (no gc).
- Group B, run `~/build-pause/20261223133441`: 81 steps, schema generate and index check, twins (check: drift 0), damage checks.
- `~/norm-frozen` stamped 2026-12-23T14:38:48 (202,418 files, 82 s, nothing changed during the copy, 1 relative link inside the copy). The freeze script replaced the old copy.

Left out: `queue-fields` and `red-fixes` (admission protocol change, see `protocol-change-install-2026-12-23.md`). The `arena-tests` step refused 4 raster test files and left them as they were. Manual step left: design case markers (122 to decide).

Differences from the after-hashes:
- `host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs`: g1-m20 version, accepted by the coordinator; named with its hash in `ACCEPTED` (`build-pause-verify.ts`).
- Edited after the freeze (14:46:51, one `schemaBytes` value 32164 -> 32218): `en1995 … 🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` and `🧫️fixtures/🎛️semantic.json`. Not repaired, not in `~/norm-frozen` until en1995 is synced.

Freeze gate: the freeze step was refused because of the accepted file, so its command (`norm-frozen-sync.py freeze`) ran directly.

Locks: `✏️s/Cargo.lock` is identical in live and frozen; `metadata --offline --locked` fails on it in both (`plist 1.11.0` not in the local offline index; the version was in the lock before the pause). None of the 15 norm workspaces in live passes `--locked`; `norm-frozen-build.sh` fits the lock inside the frozen tree (seen for en1990).

How to go back:
1. Group B patches and rows: `build-pause.ts --undo=all --run=~/build-pause/20261223133441` (generated schema output and twins are not undone; run `repo schema generate` and `repo schema twins generate` after).
2. Binary: `sh install-a.sh --back`.
3. Group A patches: `build-pause.ts --undo=all --run=~/build-pause/20261223124659`.

The build-pause tests run from the repository root as well (20 pass): they set `GIT_CEILING_DIRECTORIES` above the temp directory.

## Second batch (groups `c1` norms, `c2` repo tool): rehearsed on a copy only

- `build-pause.ts --group=c` (rehearsal): 47 of 47 steps, 769 files, after-hashes 0 differ, undo 0 differ. Nothing is in live.
- `c1` before `c2`. `--group=a`, `--group=b` and a run without `--group` never include them.
- One norm patch at a time: `build-pause.ts --group=c1 --only=<patch step>,second-schema-generate,second-schema-index-check,second-twins,second-twins-check,second-damage-before-freeze[,second-freeze] --go`. A need counts when an earlier run applied it and it was not undone.
- `--go` refuses while `norm-queue.sh` or a build runs, and while `sync-damage-check.py 240` finds something (until about 15:55 on 23 December: old g1-m14 rows whose files the pause rewrote).
- `second-freeze` replaces `~/norm-frozen`; leave it out while a norm runs in it.
- `second-freeze` compares all applied runs first: a later hand edit of a file the pause wrote refuses it until the path and hash are named in `ACCEPTED`.
- Patches that do not apply without their need: `iso16757-rollup-dash`, `iso16757-diagrams-dash`, `picker-every-choice`, `vdi3805-key-pickers`, `tree-keys-shared-table`, `en1996-inputs-and-support-sides`, `en1995-document-stand-ins`, `en1991-roof-shape-tables`, `en1996-situation-and-choices`, `en1996-in-plane-without-load-case`, `en1992-wall-end-and-choices`, `din4108-region-d`. Other needs in the step list follow the order table (compile or meaning), not the text.
- None of these patches is compiled.

## plist 1.11.0 (offline lock check of `✏️s/Cargo.lock`)

`repo cargo` uses `.cache/b/r/m/cargo/home`. It holds `plist` 1.9.0 and 1.10.1; its index entry is from 20 December and ends at 1.10.5. The lock with 1.11.0 is the committed one, so it was resolved on another machine and this machine never fetched for it. Fix without touching the lock: `repo dependencies sync --all` (or `--scope <owner>`). Not run: it downloads from the registries and needs the user's yes.

## Full norm batch, group `c1` (23 December, 15:20): rehearsed, waiting for the coordinator's word

- 50 of 50 steps rehearsed; 1,452 files; after-hashes 0 differ. Replaces the counts of the section above.
- Added: `en1995-document-inputs`, `en1997-picker-branches` (`1861490bf604`), `en1996-rows-that-need-a-load`, `en1993-stand-ins`, `complete-examples-en1994`, `golden-writes-only-on-request`, removal of four unread registry rows, the mutation leaf taxonomy and the DSL schema index generation.
- Apply: `build-pause.ts --group=c1 --go` (queue stopped, no build running). It ends with its own freeze; `~/norm-frozen` must exist before it.
- Its final comparison and freeze gate look at this run's journals only. Damage rows count from 14:40.
- `new-names.py`: 57 new names, 0 gone; all are standard methods or framework names. `rustB-audit.mjs` over 15 norms: one finding, `is_err_and` in EN 1990 (a standard method, not a fault). Both ran before or without `golden-writes-only-on-request` except the name check and the EN 1998 audit.
- Not proven: nothing of the batch is compiled.

## c1 in live (23 December, 15:21 to 15:35), freeze still to come

- Run `~/build-pause/20261223142151`: all patch and row steps applied, without `second-freeze`, beside the queue held at limit 0 (`--held-queue`).
- `repo run` cannot load the root workspace (peer packages `original-turn-output` and `original-actor-context` are listed in the root `Cargo.toml` and have not arrived). Not touched. `finish-commands.ts` ran the command steps: taxonomy, schema generate, DSL index shards (7), index check (passed), twins (nothing to write), twins check (drift 0).
- Also broken in live by a peer change held by the replica: `repo` cannot load `🗄️cas/🗃️store/🔁️sync/🟦️.ts` (`restoreCasObjectSyncV1` missing); it starts the stored generation instead.
- `--verify --run=…`: 1459 files, 2 differ: `🧰️framework/Cargo.lock` (replica) and the Tree component test (replica added tests on top; the batch's lines are there).
- Damage check: 2 rows, g1-m20 `viewport3d` lowering and its unit test; the coordinator checks them.
- Frozen copy, on the coordinator's word after EN 1990: `python3 -I -B norm-frozen-sync.py batch ~/build-pause/20261223142151`. Rehearsed on a clone: 1,442 files, 0 removed, all 1,459 journaled files hold the run's result; `framework/Cargo.lock` and the Tree test take the run's version, not live.
- Going back: `build-pause.ts --undo=all --run=~/build-pause/20261223142151` (generated outputs are not undone by it except where a journal holds them).

## Taxonomy generator and macro leaves (17:25)

`taxonomy()` dropped the six EN 1998 tank shell events: their `MutationKind` comes from `implementation!` in `🏭️silos-tanks-tank/🛢️shell-events.rs`. `macroSemantics` now reads verb, entity, kind and record from the invocations (test: `🌎️hub/🧩️compositions/📕️norm/🧪️tests/🔬️mutation-leaf-taxonomy`). The regenerated file has the same 2869 rows (EN 1998 385, EN 1997 226) as the hand-restored one; it differs in byte order of `source` and in one selector that lacked the schema-required `"key": null`.

The check function ends by running that test through `runCmd`, which needs `repo`'s script providers: called directly with bun it stops there; `bun test` on the folder runs it alone.

`finish-commands.ts` books itself (900 MB) when it has no grant, goes on past a failing `-check` step (which it no longer journals) and names an end from outside.
