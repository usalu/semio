# Round 18: the state with the outcome packages, compiled as a whole

23 Dec 2026, macOS. Live as of about 13:06 plus `with-outcomes/after-packages.patch` and `18-plan-refusal-exit.patch`.

## Build

All six crates compile without an error (`repo-cli` with all its test programs, command tree, native stage, producer, generation reader, build graph), 13:06 to 13:13. The compiler gate, the installer's start program and the file watcher compile too; the gate's own tests pass.

## Tests

15 programs, 469 passed, 3 failed, 11 ignored (they need a real checkout or are started by a script). The five separate programs of `repo-cli` ran, three of them for the first time on this state: `test-file-verdict`, `raw-verb-help`, `installed-startup-observations`. All five pass.

| Failed | Cause | Repair |
| --- | --- | --- |
| `the_native_producer_gives_cargo_owners_the_definitions_typescript_infers` | My test compared two different steps: TypeScript before the crate preparation, native after it. The program is right: it takes only dependencies from the prepared form, never inputs | In `after-packages.patch`: TypeScript prepares too, and the test expands the short native form `{closureOf, tests}`. TypeScript side passes |
| `sealing_again_leads_out_of_a_stale_report` | Red on live. The fixture names the executor `nx:noop`; the producer only knows `repo:noop`. It does not need a real checkout, as the note of the packages says | `19-two-red-tests.patch` |
| `a_tool_declared_as_reading_writes_nothing` | Red on live in a fresh folder, green in a used one. `file list` puts a marker below `.🧬semio/🦑️repo/⚡️cache`; the test leaves the cache folder out but not the two folders above it | `19-two-red-tests.patch`: the test creates these two folders first |

## Second build: `repo-cli` library tests with 18, 19 and 20 (13:29)

Compiles. 327 passed, 2 failed, 7 ignored. Green now: `a_tool_declared_as_reading_writes_nothing` in a fresh folder, and the cases of patch 20.

| Still failed | Cause | Repair |
| --- | --- | --- |
| `the_native_producer_gives_cargo_owners_…` | Only the number in a group name differs (`commandSources2`, TypeScript `commandSources0`): TypeScript merges equal lists, native keeps one per target | The test now ignores the number. It does not compare the content of these lists |
| `sealing_again_leads_out_of_a_stale_report` | A fault in the program, hidden before by the wrong executor name: the native producer sealed `SEMIO_SOURCE_CLOSURE_<digest>` inputs, and the reader refuses a graph that holds one (`Corrupt`). TypeScript puts the listed files in their place before sealing; the native producer did that for lock files only | `21-readable-native-seal.patch` |

**By reading, every native seal of a tree with such an input is affected, so also one of the real tree. Do not make the native seal of the quiet window before patch 21 is installed.**

Patch 21 puts the files in place for both kinds. `contract-inputs.json` holds four cases and two refusals; TypeScript's own function passes them (5 tests). **Compiled at 13:53, see "Round 21" below.**

### Law: a seal is read back before it becomes the current graph

Also in patch 21, for both producers. The written manifest and assembly are read from disk, their checksums compared, and the reader of the whole graph queries has to accept them. Only then does the pointer change. Otherwise the old graph stays current and the command fails with a text in both languages.

- Native: the producer calls the reader in the same process. A seal for readers above 128 MiB is refused before anything is written, with its full size and the limit in the message. A seal without a reader is refused too.
- TypeScript: the writer sends both to the installed `repo` program that also serves the queries. If no such program is bound to the process, only the checksums are compared. A generation without an assembly still passes, because TypeScript readers use the fragments.
- Both sides run the steps of `read-back.json`. TypeScript passes them. The installed program accepted a valid generation and refused one with a `SEMIO_SOURCE_CLOSURE_…` input and a cut one.
- Neighbouring TypeScript tests pass, except two that fail the same way without this change: `handover` (stale code) and "the reference lease is exclusive…" (30 s limit).
- Not measured: the extra time per seal, and per published wave of a TypeScript seal. No type check was run.

### What starts a native seal

By reading the live source: only `repo graph` with the fresh policy and without `--file`. The automatic reseal in `🗂️queries/🦀️.rs` looks unreachable.

**Open:** the sealed graph grows because the file lists are written out. The limit is 128 MiB; above it the producer writes no readable graph. The size for the real tree is not measured, so the first native seal must be checked for it.

This also answers the open point of round 17 for made-up crates: both producers name the same crates. For the real tree `compare-graphs.py` has to show it.

Seen on the way, not changed: `file list` starts the current program again to refresh its index. In a test that is the test program itself, which refuses the unknown argument and ends.

## Planning time with the installed generation 35d30b11

`compare-routes.py --without-graph --only=shell,small,go,many`, no sealed graph, load 12 to 17. Interrupted after the first TypeScript sample, so there are no medians; the native figures are the last of three samples, from the profile of the program.

| Command | Route | Time |
| --- | --- | --- |
| `run @semio-tech/framework-actor:test` | native, no TypeScript process | 128 ms |
| `run @semio-tech/repo-events-go:test` | native, no TypeScript process | 120 ms |
| `run workspace:agents-check` | hands over to TypeScript | 17 ms until then |
| `run-many --targets=test --projects=…` (two projects) | hands over to TypeScript | 23 ms until then |

The TypeScript route did not finish the plan of `workspace:agents-check` within its limit of 120 s in any sample; it was waiting for memory. A comparison of both routes therefore still needs the quiet window. Peak memory of the native route was not recorded.

## A dry run that waited

`repo --tool=semio run @semio-tech/framework-actor:test --dry-run` stood at 0 % CPU while the comparison script ran. The script had set `SEMIO_BUILD_PARALLEL=2` to choose the TypeScript route: the native planner handed every command with this variable over. TypeScript reads the graph in a worker that asks the host for 4,459 MB; the log of the same route for `workspace:agents-check` shows it queued for more than 90 s and then going on with 1,068 MB.

`20-dry-run-without-waiting.patch`: a dry run is planned natively when the variable holds a positive whole number, because the number does not change the printed plan. An unreadable number, a real run and `--dry-run` after `--` stay as they were. Five new cases in `🗂️queries/🧪️tests/tools.json`. Compiled, passes.

The comparison script now chooses the TypeScript route with `SEMIO_OFFLOAD=never`; its own test passes.

**Still open:** dry runs the native planner cannot answer yet (`run-many`, `affected`, `exec`, targets of the root project) go to TypeScript and may wait for the same grant.

### Way out of an unreadable private graph

If the private graph is found damaged while it is read, this process passes it over and asks again. The shared graph answers if there is one, and one sentence says that the private graph was passed over. `show projects` and `show targets` answer from the declarations without any graph. Every other query ends with one sentence that names the command for the shared graph (`--file=.cache/graph.json`, TypeScript producer), not the one that made the private graph. The general refusal text names that command too. Test case: `private-aside.json`. Compiled as a library; its test was not built, because it belongs to `repo-graph-generation-reader`. Limits: a private graph whose manifest is damaged is skipped without the sentence, as before; the next process finds the damage again.

### Estimated size of the real seal (no seal was made)

`estimate-seal.py` and `estimate-seal-lists.py` read the sources of 5,457 crates (without tickets and fixtures).

| Part | MB |
| --- | --- |
| File lists of the crates, written out per input group | 110 to 121 |
| of that: the same 16 helper files, repeated in 4 to 5 groups of each crate | 54 to 68 |
| File lists of 31 narrowed targets | at most 24 |
| Everything else (targets, patterns, edges) | at least 23 (figure of an earlier ticket, 6 December) |
| Limit | 134.2 |

So 133 MB at the least, probably 145 to 165. A real native seal of 8 December had 95.2 MB; whether it held the lists was not recorded. **The lists have to be stored once.** The TypeScript producer writes them out too and has the same limit; above it, it publishes a graph without an assembly, which the native queries refuse.

Proposal: each project row holds its files once, and the input groups name them by position. The estimate for the crate lists is then about 26 MB. One table for the whole tree would be smaller (17 MB), but every query for one project would have to read it, because it sits in the end row. The reader puts the lists back in place, so the answers stay the same. Touched: the assembly schema, both writers, and the Rust readers (whole graph, one project, inputs, task plan).

### Round 21 (23 December, 13:52 to 13:54, macOS)

`repo-graph-producer`, `repo-library-build-graph` and `repo-cli`, library tests only. Everything compiles after one repaired lifetime error in `seal.rs`.

| Program | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| `repo-graph-producer` | 28 | 0 | 0 |
| `repo-library-build-graph` | 44 | 0 | 2 |
| `repo-cli` | 328 | 1 | 7 |

`sealing_again_leads_out_of_a_stale_report` passes now, so a native seal can be read.

The failure is a real fault, also live: `the_native_producer_gives_cargo_owners_the_definitions_typescript_infers`. For the test target of a crate the native producer left out `SEMIO_TEST_LEVEL`, `SEMIO_TEST_BUDGET_MS` and `SEMIO_BUILD_BUDGET_MS`; TypeScript adds them for every target that runs tests. The wrong number of a source group had hidden this in the rounds before. Repaired in `targets.rs` (one condition) and in the expectation of its test, both in `after-packages.patch`. **This repair is not compiled.**

## Round 22 (23 Dec, 14:00): every target kind compared, one fault left

Compiled: `repo-graph-producer` and the library tests of `repo-cli`, no error. Run: `repo-graph-producer` 28 passed; `repo-cli` 328 passed, 1 failed, 7 ignored. The TypeScript side of the shared table passes (1 test, 40 checks).

**Table.** `declared-crate.json` now names eight kinds (crate and package, each build, check, lint, test). Both tests fail if a kind has no case.

**Fixed and confirmed.** The three missing test inputs (`SEMIO_TEST_LEVEL`, `SEMIO_TEST_BUDGET_MS`, `SEMIO_BUILD_BUDGET_MS`): the crate leaf `leafTest` now equals TypeScript.

**Still red.** `the_native_producer_gives_cargo_owners_the_definitions_typescript_infers`, case `declaredTestReachingCargo`. The test stops at its first difference, so the cases after it (crate lint, package build, check, lint, test) have no native result yet.

- TypeScript follows the modules a script imports. If they reach the Cargo test driver, the native build or the Wasm build, it wraps the command in `native owner-command` and adds `.config/nextest.toml` as an input (`project-assembly/🟨️.mjs`, `nativePolicyTarget`).
- The native producer looks only at the command text (`targets.rs`, `wrap_owner_command`). For `repo ./📜️script.ts test` it neither wraps nor names `nextest.toml`.
- Size: 2,112 declared crate targets name only a script (static count, 14:01). Among the declared `build`, `check` and `test` targets, 558 reach a driver by the earlier estimate in `owners.md`.
- Effect: a native seal would leave these targets cacheable with an incomplete key. By reading; no seal was made.
- Why not repaired at once: the Rust module walker (`generated_dependencies.rs`) cannot tell which branch a script takes for its command words and marks such walks as unsure. Taking its larger answer would wrap targets that TypeScript does not wrap.

**Proposal.** (1) Give the walker the question "does this entry reach one of these folders, for these words", with a shared table filled from TypeScript. (2) Where the answer stays unsure, seal the target as not cacheable and count it. (3) Let the test collect all differences instead of stopping at the first.

## Stored crate test results without the test level (23 Dec, by reading and listing)

- No local store was found: no `semio/actions` folder in the mounted images or plain folders under `.cache/b`. The products image `.cache/b/p` is not mounted; its content was not looked at.
- The direct engine declines a request with cacheable tasks, unless `--skip-remote-cache` is given, while a remote cache is configured (`direct_engine.rs:481`). In this session the endpoint is set and `.cache/f/cache-facts.json` exists (since 22 Dec 14:17). Before that, and on other machines, this was not checked.
- The remote cache was not queried.
- The faulty definitions only come from a native graph. Live makes one only on `repo graph` with the fresh policy and without `--file` (by reading). Definitions from a TypeScript graph name the test level.
- An entry cannot be recognised afterwards: it holds only version, key, task, files and digest, and the key is a hash. Only its task name shows (`<crate>:test…`).
- A repaired definition gives another key, because the names of the environment inputs are hashed. The repaired route therefore does not hit an old entry.
