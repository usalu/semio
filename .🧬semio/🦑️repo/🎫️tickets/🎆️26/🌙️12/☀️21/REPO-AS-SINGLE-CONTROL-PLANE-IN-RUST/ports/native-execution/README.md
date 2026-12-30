# 🏃️ Native execution of `repo run`, `run-many`, `affected`, `exec`

Design: `design.md`. Engine contract: `interface.md`. Patches are cut with `make-patch.sh` against the tree of 22 Dec 23:25.

## Order and state

State of 23 Dec, late morning. "Compiled" means: in the tree copy with all of turn 5 applied, on macOS.

**Live since 23 Dec: 0, 0b, 1 to 6b (03:43), 0c, 7, 8 (05:35), 7b, 7c, 11, 11a, 11b (09:48).** Open, in this order: `../graph-without-nx/cacheable-outputs/cacheable-outputs.patch`, 7d, 12, 13, 14, 16, 17, then 15 together with 9b (a changed lock can start an install), 9c, 10. This chain was applied to copies of the live files (`chain-check.py`): no offset, no failed hunk. The first seven go through one compile round, `round-18.sh` (`typescript` needs `BUN` and `PYTHON`: the pinned Bun and the interpreter under `.cache/b/d/m/python/environments/`). 8b waits for P10, 9 for the watched first attach.

Scripts for the time after the next install: `compare-graphs.py` (native against TypeScript graph), `crate-from-start-to-finish.py` (one crate, `crate-run.md`), `compare-routes.py`. What is missing: `what-is-missing.md`. The joint round after turn 7: `round-7.md`. The comparison of both routes is `compare-routes.py`; how to run it: `comparison-targets.md`.

**Since 23 Dec, noon:** the outcome packages are in live first. Apply `with-outcomes/after-packages.patch` in place of `cacheable-outputs`, 7d, 12, 13, 14, 16 and 17, then `18-plan-refusal-exit.patch`, `19-two-red-tests.patch`, `20-dry-run-without-waiting.patch`, `21-readable-native-seal.patch`, 15, 9b, 9c, 10. Compiled and tested: `round-18-results.md`. Details: `with-outcomes.md`.

**Since 23 Dec, afternoon:** 18 to 21 are live (14:17). Next, in this order: `22-unknown-projects.patch`, `23-two-checkouts.patch`, `24-imports-and-file-lists.patch`; state and open points in `round-24-results.md`. 24 waits for one more compile and goes live only with a new install.

| # | Patch | State | Checked | Not checked |
| --- | --- | --- | --- | --- |
| 0 | `0-options-env.patch` | written: the two rules of `outputs-rules.md` in TypeScript | with 0b and 1: 84 TypeScript tests pass, 1 fails (a picomatch comparison in a stub; fails without the patch too); 30 of the 56 new or changed cases were red before | full typecheck, Linux, Windows |
| 0b | `0b-link-outputs.patch`, same turn as 0 | written: three targets declare their receipt instead of a link, `stdio-js` gets its `artifactPackage`, with a law | law red on all three first, then green | a real build of the three targets |
| 1 | `1-cases.patch`, after 0 | written: 167 cases, 13 sections | as 0 | TypeScript as 0; every section is now read by a Rust test |
| 2 | `2-engine-cache.patch` | written, reviewed | engine 54 of 54 tests (23 Dec 03:17), with `chains` and `reuses` | Linux, Windows, both engines on one real store |
| 3 | `3-engine-run.patch` | written, reviewed | as 2 | as 2 |
| 4 | `4-products-writer.patch` | written, reviewed | without 9: 29 tests pass, 1 ignored (reads the live graph store) | Linux, a real products image |
| 5a | `5a-grant-shape.patch` | turn 6's edits, cut unchanged | as part of 5 | as 5 |
| 5 | `5-run.patch` | written, reviewed; needs turns 5, 6 and `ports/outcome-packages/P0-foundation.patch` | repo-cli: all 270 library tests and the 12 of its four integration targets pass with 2 to 6b; 2 ignored; TypeScript half: 10 tests | Linux, Windows, a real sealed generation, a real products image, timing |
| 6 | `6-many.patch`, on top of 5 | written, reviewed; `many.md` | as 5; build graph, generation reader, task model and catalogue tests pass; TypeScript 49 (its author) | as 5 |
| 6b | `6b-default-parallel.patch`, on top of 6 | written: without `--parallel` the memory of the host counts, as in TypeScript; a container's own memory limit is not read (the capacity grant sees it) | as 2 and 5 | as 5 |
| 0c | `0c-pin-toolchains.patch` | **live since 05:35.** `repo` sets `RUSTUP_AUTO_INSTALL=0` and `GOTOOLCHAIN=local` for itself and every child, on every route | compiled in `repo-cli`; its test passes | Linux, Windows |
| 7 | `7-owners.patch` | **live since 05:35.** Plans of one target from the live declarations, without a sealed graph; `owners.md` | compiled; shared cases green in Rust; plan 86 to 251 ms warm in a debug build, 29 MiB | the whole command after the install, cold start, Linux, Windows |
| 7a | `7a-inputs-refuse.patch` | ready to go live: `repo inputs` without a readable graph refuses natively like `graph` and `show`, instead of starting Bun; a leftover of turn 7 | compiled; `start-budget` 2 of 2 | |
| 7b | `7b-dependencies.patch`, after 7 and turn 17 (`source-set/apply.sh`, `driver/wire.py`, `computed-imports.patch`), which holds the scanner change since 04:54 | **live since 23 Dec, 09:48, `round-17-results.md`.** written, reviewed, re-cut on turn 17 and on the split of the graph producer (23 Dec, 08:22), which gives `repo-cli` the new dependency `repo-graph-inputs`: `Cargo.lock` needs `cargo update --workspace --offline` after it; `owners.md` | compiled; all library and integration tests of `repo-cli` pass; 5 TypeScript tests | Linux, Windows, real targets from a sealed graph, times |
| 7c | `7c-owner-runs.patch`, after 7b | **live since 23 Dec, 09:48, `round-17-results.md`.** written; a direct run from live declarations rechecks what it read right before the first task, and says in both languages when something changed; its task definition is held equal to TypeScript's by one shared file | as 7b; 1 TypeScript test | Linux, Windows, real targets from a sealed graph, times |
| 11 | `11-owner-commands.patch`, **after turn 17, 7b and 7c** (7d optional) | **live since 23 Dec, 09:48, `round-17-results.md`.** written and reviewed, three corrections made. The engine runs `build`, `check`, `test` of Cargo packages by starting the existing wrapper with its own authority envelope; two runtime inputs of the key are answered without a process; `owner-commands.md` | as 7b; both proofs of 11b | Linux, Windows, real targets from a sealed graph, times |
| 11a | `11a-relative-commands.patch` **in one step with** `11a-producer-half.patch` here (the split layout; `../graph-without-nx/11a-producer-half.patch` is the same change for the old layout), after 11 | **live since 23 Dec, 09:48, `round-17-results.md`.** written and reviewed: wrapped commands name their script from the working directory, so two checkouts get one key. Not `{workspaceRoot}`: Nx refuses that token inside a command | as 7b; `repo-graph-native-stage` 8, `repo-graph-producer` 33; TypeScript: two checkouts 5, source path 5, Cargo execution 25 | no real graph inferred; `compare-producers.py`; Linux, Windows |
| 11b | `11b-proofs.patch`, after 11a | **live since 23 Dec, 09:48, `round-17-results.md`.** written, test files only: a cached result starts no extra process (`count-processes.sh`), and the engine really starts the wrapper (`wrapper-proof.sh`); `11b-proofs.md` | both proofs passed on macOS | Linux, Windows: the proofs use the macOS sandbox |
| 12 | `12-platforms.patch`, after 11b | written, reviewed: Windows paths in the native producer (before, by reading, it would have refused every crate script there), Windows and Linux cases that run on this Mac; `platforms.md` | 38 TypeScript tests pass | not compiled; nothing ran on Linux or Windows |
| 13 | `13-native-plans.patch`, after `cacheable-outputs.patch`, 7d and 12 | written: plans may ask the native store second, only for opened kinds of target. **Opens nothing yet**, so `repo` behaves as before; `native-plans.md` | 2 TypeScript tests; the Rust files parse | not compiled, no Rust test ran |
| 14 | `14-install-output.patch`, after 13; needs none of the others | written: `repo run repo-mcp:install --output=static` works again, and the install gets its capacity advice again; `install-output.md` | the dependency-capacity tests: 27 pass (before: 17 pass, 3 fail) | `repo-cli` compiled with the changed schema; two test files on a full copy; a real install |
| 15 | `15-teaching-lock.patch`, before 9b | two rows of `🎓️teaching/bun.lock` still said `next` `^15.3.3`, while two manifests say `15.5.28`; the package entries were right already | Bun accepts the lock offline (before: refused), with and without 9b | a real install; whether the changed lock starts one by itself |
| 16 | `16-retired-grow-test.patch`, any time | deletes `💽️image-recovery/grow.test.ts` and the three data files beside it, which nothing else reads. The command `cache-grow-rust` was retired on purpose: commit `95907161be5` (17 Dec) removed its target, route and function and added the passing test "retired image commands take ordinary source handling", which names it | applied to a copy of the four files: gone with `patch -p1 -E`; **without `-E` macOS leaves them behind empty** | |
| 17 | `17-capture-test.patch`, after 14 | test only: the recovery test read captured files from a field the capture no longer has (`base64`), and expected refused `--parallel` values to be passed on | on a full copy: 12 of 12 pass (before: 11 of 12) | |
| 7d | `7d-crate-definitions.patch`, with `../graph-without-nx/cacheable-outputs/cacheable-outputs.patch` | test only, re-cut on live. Decided: a crate's `build` without declared outputs is not cacheable; the native producer is repaired by that patch | its TypeScript test passes; applies exactly | the Rust twin after the repair |
| 8 | `8-mcp.patch` | **live since 05:35.** MCP `run`, `run_many`, `affected`, `exec` through the same native commands; `mcp.md` | `repo-mcp` 62 of 62 | a real call through the MCP server, Linux, Windows |
| 8b | `8b-mcp-languages.patch`, after 8 and P10 | **held back**: one word ("running"); re-cut after `outcome-packages/P10` so that it uses P10's text file instead of a second one | applies after 8, before and after 9c; 5 TypeScript tests | not compiled |
| 9 | `9-native-attach.patch`, on top of 4 | **held back**: goes in for everyone only after the coordinator and native-run have attached the real products image once, watched | compiled with 4: 35 tests pass on fake hosts; the test with a real 32 MiB image of its own passes (attach, detach, late first attach, cancelled attach; attached images the same before and after) | the real products image; Linux; Windows; the test that reads the live store |
| 9b | `9b-remove-nx.patch` | re-cut on live (now with the five product workspaces); no test reaches Nx except through the helper (law); first `tools setup nx` after it downloads about 222 packages (the user's yes); `remove-nx.md` | applies exactly after 13 | see `what-is-missing.md` |
| 9c | `9c-nx-request.patch`, after 9b | refitted: only `--tool=nx` or `tools setup nx` may fetch Nx | applies exactly; TypeScript tests in `what-is-missing.md` | not compiled |
| 10 | `10-default-semio.patch`, after 9c | refitted; `default-semio.md` | applies exactly; TypeScript tests in `what-is-missing.md` | not compiled; conditions 1, 3 and 4 open |

`9b-remove-nx.patch` (Nx out of the root manifest and lock) comes before 10; see `remove-nx.md`. It deletes one file (`🛠️tools/bun.lock`), so apply it with `patch -p1 -E` too.

Build and test: `sh check.sh <check\|test> <log name> <crate without "semio-framework-">`, own build folder in the quiet image. For several crates use `together` instead of `test`: one build for all of them (one crate after another built many dependencies 8 to 10 times), then `run-programs.py` runs each test program with a limit of 5 minutes and leaves a stack sample of one that exceeds it. It does not run doc tests; `repo-cli` and the build library have none. `Cargo.lock` needs `cargo update --workspace --offline` once 2 is applied.

## Order against the live tree (turn 5 live, turn 6 not)

2, 3, 4, 5a, 5, 6, 6b; 9 later. `ports/outcome-packages/P0-foundation.patch` first if it is not in yet. `5a-grant-shape.patch` holds turn 6's own edits of `direct_grant.rs`, `current_plan.rs` and `direct-grant.rs`, because 5 and 6 build on them and turn 6 comes later.

`order-check.py <scratch> <repository> <ticket>` applies all of them to copies of the live files: every patch applies and the result equals the tested copy. Afterwards turn 6's `../test-file-native/wire.py` finds all its edits done or possible except one: `(current_plan.rs, "deadline: None, learned: … };", "… shape: None };")` must be removed from its list, slice 6 fills that field.

`Cargo.lock` is not part of the patches. 9b, 9c and 10 are not covered by it yet.

## Decided: the default tool, patch 10

The registry of build backends names `nx` as the default. Without `--tool=semio`, only `run` of an uncached literal script starts natively; cached tasks, `run-many`, `affected` and `exec` still go to Nx. The goal "without Nx" is reached only when the default becomes `semio`. The coordinator decided so on 23 Dec: a turn of its own after 0 to 6; conditions and state in `default-semio.md`.

## Differences from the TypeScript engine, on purpose

Marked `nativeOnly` in the cases, which also state what TypeScript does today:

- A corrupt blob is a miss; TypeScript restores it unchecked.
- A failed cache write leaves a green task green; TypeScript fails it.
- Under `--bail`, tasks behind a failure are skipped; TypeScript calls them cancelled.

## Faults found in the TypeScript engine, not fixed here

- A heartbeat that runs while the lock is released reports a finished flight as lost (11 of 300 at a 1 ms heartbeat; much rarer at the real interval, not measured).
- Restoring a glob output keeps files that match the glob but are not in the entry. The native engine does the same: deleting by glob could remove what another target wrote. A declared folder is replaced whole in both.
- An output declared with `{options.env.…}` is never filled in, so it is silently captured as empty. Repaired by 0; `options-outputs.md` lists the 51 declarations, all correct.
- An output that is itself a link is stored as a link, so a hit can stand before files of other inputs. Repaired by 0 and 0b.
- A readiness marker early in an output chunk of more than 4096 characters is missed.
- Inputs that change while the task runs are not noticed; the result is stored under the old key.

## Decided in review

- The native restore builds outputs beside their target in `.tmp-semio-restore-…`. The root `.gitignore` covers `.tmp*`, and the replica follows that file; under the first name, `.semio-restore-…`, half-built outputs would have been copied to all machines.


## Test environment

- Library tests of repo-cli need a copy of `~/Library/Caches/semio/inference-conformance` below the scratch `HOME` (5 MB); without it the two native graph seal tests fail with `implementation-Unavailable`.
- Integration targets find the root by `MODULE.bazel`: the copy needs the tracked files of the root.
- `public_go_cohort_selects_exact_physical_package_routes` (test-file plan, not touched by these patches) wants `SEMIO_TEST_ARTIFACT_DIR` inside the checkout: `ARTIFACTS=<copy>/.cache/test-artifacts sh check.sh …`. Failed with the folder outside; not repeated yet, the disk was below 13.5 GiB.

## 25 — the recorded handshake (separate from 22–24, any order)

`25-recorded-handshake.patch`: the recorded tool list of the repository server becomes the whole one (90 instead of 64 names), and every reader of the record (Rust test, Rust and Go adapters) refuses an answer with `nextCursor`. The list was derived from the command declaration and `📋️surface.json` with `expected-tools.py`, not copied from the server. Compiled on macOS in round 26 and compared with the server's own answer: 90 names, no `nextCursor`, passed. The Go and Rust harness adapters were not built or run.
