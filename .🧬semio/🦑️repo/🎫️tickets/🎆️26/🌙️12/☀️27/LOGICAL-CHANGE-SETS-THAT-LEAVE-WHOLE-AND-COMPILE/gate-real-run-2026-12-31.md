# 🛎️ First real answer of the compile gate, and its Rust check on carried source (31 December)

`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `O` = `B/🌐️remote-execution/🚀️offload`, `CG` = `…/🤝️shared-worktree/🧩️change-group`.

## The two routes

| | (a) checkout gate, kind `cargo` | (b) `cargo carried` |
|---|---|---|
| Can report red (read) | **no**: the worker hands on Cargo's exit 101 (`O/🔬️checkout-test/👷️worker/🟦️.ts` `finish`), the client takes anything but 0 and 1 as "no verdict" (`O/🔬️checkout-test/🔌️client/🟦️.ts:140`), the gate counts `worker-lost` and asks again until it gives up | yes, the operation answer keeps the exit code |
| Worker replica | must cover the author's cut and hold every base (`👷️worker/🟦️.ts:142`) | not needed (`standaloneCarriedCutV1`) |
| Target and compile cache (read) | `repo cargo --store=shared`, store `.cache/b/r` of the worker; overlay below a new path per request | the same store, `--fresh-lane`, tree `.cache/f/w/0/t` |
| Declared memory, jobs | 6144 MB (unmeasured class), 1 to 4 jobs | 1536 MB, 1 compiler |
| File, line, message | parsed from JSON, first error per crate; the gate drops the line | rendered text on stderr only; JSON lines are artifacts alone |

Route (a) was not measured (the dry run of it was stopped to free the hub). The same fault is in land's Rust gate (`B/🦀️rust-change/🚦️gate/🟦️.ts:206`, same client): not changed here. The type check is not affected: `repo typecheck` exits 0 or 1 (`B/🔬️typecheck/⌨️command/🟦️.ts:147`).

## Trial runner `gate-real-run.ts`

Crate picked by the Rust graph (smallest compiled closure with 1 to 5 direct dependents and a lock file): `process3d-snapshot-sql`, 0 local dependencies, 1 dependent, 2 crates, of 5,734.

| Without a worker | Result | Figures |
|---|---|---|
| `names` | refused, `missing-file` names `🩺️gate-probe.rs` | 15 s script, 63 s with the hub's queue, peak 193,728 KiB |
| prepare (graph, closure, folder) | closed set of 2; folder 2,493 files, 19.5 MB | 1,075 s wall, of it graph 960 s (load 70 to 110), folder 46 s, peak 430,880 KiB |
| dry, way (b), good | request accepted up to the scheduler, g1-m21 Ready | 16 s, peak 318,480 KiB |
| upload of each folder | good 49 s, broken 46 s | peak 273,632 KiB |

First real run (`good`, by the coordinator, 05:24): Cargo exit 101 because live's lock of the process3d workspace does not fit; transfer and answer work, 28.5 s, 129 MB on the worker (coordinator's figures). The coordinator prepares and runs both cases anew.

## Stage `~/.local/share/semio/gate-checks-by-carried-source-stage` (after `fourth-step-of-set-gate-3-stage`)

- Kind `cargo` of `🚦️gate/🛰️fleet` runs `cargo carried` (`🚚️carried`): check, prototype, parallelism 1, `--lib` when every crate has one, target "any" worker with the avoided machines claimed. `typecheck` is unchanged.
- `🧳️source` selects and lays the folder in TypeScript. No such list existed: `📤️send` walks a folder, the change graph lists no files. Reused: `reachedFilesV1` (modules, `#[path]`, `include!`, `bindgen!` paths). New: macro inputs (the whole schema index), tables beside sources, `#[path]` inside inline modules.
- `🦀️crates` finds owner and direct dependents from manifests alone (git's index plus the journals' paths, ticket folders left out) and judges locks by reading.
- Lock rule: unfit before the set → held, `lockUnfit`, names lock and workspace, never `passed`, never "does not build", asked again when the lock changes; unfit because of the set → red with manifest and missing line; Cargo's own `--locked` refusal is read the same way.
- Errors come from the rendered log (file, line, code, message); built crates from the JSON lines; a crate not built stays `blocked`.
- Source roots outside the package folder now count as the crate's scope. Before, a dependent's error there counted as "elsewhere" (read).
- Also touched: release, guard, change command and change-group texts (own wording for an unfit lock), adapters (`journaled`), gate schema.

### Measured

| What | Result |
|---|---|
| Lock reading beside Cargo (`locks-proven-2026-12-31.md`) | 144 of 144 fit, 130 of 130 refuse, no difference. The 17 not judged by Cargo are not on the page by name and were not compared |
| Owner and direct dependents beside `rustGraphV1`, 30 crates | all equal (before ticket crates were left out: 3 showed one extra ticket harness each) |
| Time of it | manifests once 3.0 to 5.6 s (load 60 to 80), then 22 to 1,172 ms per crate; the first answer stays at about 5 s or above on this loaded hub |
| Select and lay, `process3d-snapshot-sql` | 2,403 files, 2.4 to 4.9 s and 2.8 to 25 s |
| Select and lay, `semio-plugin-host-wit` | 9,211 files, 17 s and 16 s, 18 `.wit`, whole index |
| Author's peak | laying up to 147 MB (small workspace), 535 MB (root workspace); sending 267 MB; maxRSS of the whole Bun process |

The selection differs from `crate-folder.py` (before the fix of implicit members, compared on 2 crates): it takes test modules the script leaves out, and left out manifests of dev-dependencies of crates that are no members. Not compared again after that fix.

`crate-folder.py` and `macro-files.py` of this ticket now follow `bindgen!` paths and take the whole schema index. Checked on `semio-plugin-host-wit`: 18 `.wit`, 150 index files, 0 macro files missing.

## Not done, not known

- Stage tests: queued in the light line (`…-red-CHECK-ONLY-stage`, then the stage with 7 test files). **No result yet**, so the stage is untested.
- Types of the stage: not checked.
- No worker run of the stage. Compiler messages of a worker against the reading of the rendered log: not seen on a real failed build.
- `--message-format=json` would give machine-readable errors; it needs a change of `carriedCargoArgumentsV1` on the workers.
- The kind `cargo` of the checkout test stays in the offload code because land's Rust gate still uses it.
- No production switch was touched; nothing landed.

## Worker commands

From the checkout root; `T` = this folder, `W` = `RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/one-watched-job.py`; `--prepare` then `--upload` for both cases first:

    python3 -I "$W" g1-m21 2048 20 12 30 "$T/🗑️generated/gate-real-good.watch.log" -- repo --language=en tools exec bun -- "$T/gate-real-run.ts" --worker=g1-m21 --case=good --send
    python3 -I "$W" g1-m21 2048 20 12 30 "$T/🗑️generated/gate-real-broken.watch.log" -- repo --language=en tools exec bun -- "$T/gate-real-run.ts" --worker=g1-m21 --case=broken --send

## The broken set, run on g1-m17 (31 December, 06:18)

Same three crates as the good set of 05:55, one file with a type error (`🩺️gate-probe.rs`, trial source only, never on live). Job 294f5032, one try, run `20261231T051824031Z-39210-xdmick`.

| | good (05:55) | broken (06:18) |
|---|---|---|
| exit of the command | 0 | 1 (Cargo 101) |
| from start to answer | 81 s | 111 s by the watcher (06:18:23 to 06:20:14), 106 s by the run record |
| start until the job stood on the worker | 20 s | 42 s |
| memory booked on the worker | not noted here | 1,536 MB |
| answer | 5 artifacts, 25.3 s compiling | `error[E0308]: mismatched types`, `member-index/🩺️gate-probe.rs:4`, `could not compile semio-framework-pack-json-member-index` |

- The two patterns the gate uses to read the log were tried on this real output (in Python, with the command's own sentence before the first error taken off): exactly one error, right code, normalised file and line, right crate, among some 21,000 lines of warnings. The gate's own code has not read it yet.
- Not measured: peak memory of the compile; the worker's available memory was 7,954 MB before and 7,524 MB after.
- This proves both answers of the compile on a worker. It does not yet prove a set held or sent by `repo land change`: that needs the stages on live and the switch.
