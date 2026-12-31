# 🩹️ Old reds of the `repo` product: judged and staged, 30 December 2026

Everything ran one file at a time in light copies under `no-write-to-live.sh` (`old-reds-run.sh`, 512 MB, 240 s). No landing, no official run, no live source edited. All stages lie in `~/.local/share/semio/`.

## ⚠️ Two ways the light copy makes a test red by itself

1. **The write lock refuses the set-uid `/bin/ps`.** Any test that measures processes is red in such a copy. `ps-stand-in/ps` (columns through libproc, same output as `ps` for the columns used) goes first on the PATH with `OLD_REDS_PATH=<folder>`. With it `root-command` is 21 of 21 green on live.
2. **Folders that are not cloned are links into live.** Code that resolves real paths calls them "outside the checkout" or stops at "real authority ancestry". Clone all of `🧰️framework` when a test looks across the checkout.

## Per file

Paths: `L/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`, `P/` = `🧰️framework/🔨️modules/🏃️process/🏗️build/`.

| File | Red on live | Cause and judgement | Stage | Live → stage |
|---|---|---|---|---|
| `L/🔬️typecheck/🧪️tests` | yes, exit 1, 46/4 | One real: declaration drift (3 rows), fault in code. Two are the copy (green with all of the framework cloned). `AMBIENT LAW` not decided: see below | `script-declarations-name-every-export-stage` | 46/4 → 47/3 |
| `L/🌡️host-capacity/🧪️tests/🪨️lane-store-closure` | yes, exit 1, 0/1 | Fault in code: `disk-recovery/🧺️bounds/🔬️typecheck-state` (landed with `type-check-cache-gets-a-collector`) imports `🔬️typecheck/🟦️.ts`, so freeing a disk loads the type check, the test runner and vitest | none: needs a native change | |
| `L/📸️snapshot/⏩️advance/🧪️tests/empty-directories` | yes, exit 1, 0/1 | Fault in code: a folder the journal names as deleted, holding no file, was never removed | `an-emptied-folder-leaves-the-snapshot-stage` | 0/1 → 1/0 |
| `…/📡️feed.test.ts` | yes, exit 1, 5/1 | Fault in code: the closure is listed again only for a `Cargo.toml` learnt from the journal, not for one learnt from the change feed, nor for `package.json` | `a-changed-roster-manifest-relists-stage` (after the one above) | 5/1 → 6/0 |
| `L/🏛️sealed/🧪️tests/🧺️shared-generation` | yes, exit 1, 4/1 | Old test: `🚦️trampoline/🧪️tests/current-witness.test.ts` says a current command runs an exact capture whatever its time and promotes any drift. The corrected case asserts both halves | `the-current-door-test-runs-an-exact-capture-stage` | 4/1 → 5/0 |
| `L/🌡️host-capacity/🧪️tests/🚪️root-command` | **no**: 21/0 with `ps` | The two reds are the copy (cause 1). The same holds for the entry in `red-on-live-2026-12-30.md` of worker-readiness if it was measured this way | none | |
| `P/…/🎟️lane-loan/🌱️growth.test.ts` | yes, exit 1 | Old test: the floor went from 20 % to 15 % on 25 December (`b6a1f16bd51`); at 20 % the growth needs the loan, at 15 % it fits without. The vectors now name their floor, as the sibling `🟦️.ts` fixtures do | `lane-loan-vectors-name-their-floor-stage` | 0/1 → 1/0 |
| `P/…/🎟️lane-loan/🟦️.test.ts` | yes, exit 1 | Old test, same cause | same stage | 0/1 → 1/0 |
| `P/…/🌤️followup.test.ts` | yes, exit 1, 10/1 | Old vectors: a declared envelope is a mandatory plan with `minimumMegabytes` (docstring of `sizeHostRequestV1`, `💰️funded-plan`) | `declared-envelope-vectors-say-mandatory-plan-stage` | 10/1 → 11/0 |
| `L/🌐️remote-execution/🚀️offload/🧪️tests/🤝️eligible` (507) | yes, exit 1, 3/1 | Old test: the refusal is remembered per store address, by the HTTP content (`🧪️tests/🈵️full-store`). A made-up content object has no address and records nothing | `a-full-store-is-remembered-by-its-address-stage` | 3/1 → 4/0 |
| `L/🔬️test-file/🎯️affected/🧪️tests` | yes, exit 1 | (a) synopsis says `[--affected\|--subtree]` since `d9a463a0f42`: old test. (b) the folder `🔐️descriptors` also holds a Python oracle, which the policy selects: old case data. (c) real checkout: see below | `the-affected-synopsis-test-names-subtree-stage`, then `the-affected-folder-test-names-the-oracle-stage` | 21/3 → 23/1 (both stages) |
| `L/🌐️remote-execution/🗓️scheduler/🧪️tests/🎫️refusal-reason/🔁️ask-again` | yes, exit 1 | Old oracle, the coordinator's guess confirmed: green with `behind-workers-are-remembered` taken back (`before-landings.sh`). By the behind memory the pause doubles to 120 s; a worker whose tools stay the same is asked again, at most 120 s apart, never given up. New case and assertion say so | `ask-again-knows-the-behind-memory-stage` | red → 1/0 |
| `L/⚙️operations/🧪️tests` | yes, exit 1, 21/2 | "Fixture behind the catalogue" is only half true: the scoping fixture lacks the flag and the new synopsis, and the catalogue's `dependencies` operation lacks `--cargo-manifest` which its `sync` has (the test requires the subset). The other red (`preflight --help`) is the copy (cause 2) | `dependencies-offers-the-flag-its-sync-reads-stage` | 21/2 → 22/1 (the copy's) |
| `L/🧺️fleet-collect/🧪️tests` | **no**: 36/0 in 29 s | The 120 s of the coordinator's run is load, or that stage's text; nothing waited here. "worker overlay custody" passed too | none | |

## 🧭️ Stages that do not land like the others

- `dependencies-offers-the-flag-its-sync-reads-stage`: `stage-reach.py` says **STOP, native 4** (catalogue and both compact copies are embedded by Rust). Needs a native round.
- `the-affected-folder-test-names-the-oracle-stage`: **STOP, native 1** (`nested-suite.json` is embedded by `⌨️command/🧪️tests/🦀️.rs`, which expects exactly one file per folder row: that Rust test probably needs the same correction).
- The other nine are clean and fit live.
- Overlaps: the two snapshot stages change `⏩️advance/🟦️.ts` and `📸️snapshot/🟦️.ts`, which the unlanded chain `capture-survives-a-kill` → `queue-waits-for-a-living-capture` → `capture-looks-itself` changes too. That chain's first stage already says MOVED. The current-door stage changes a file of `publishing-holds-a-broken-file`, also MOVED already.

## 🔍️ The two unlanded stages that were to be judged

- `capture-looks-itself-stage` repairs neither snapshot red: it keeps the `materialized && cargoRoster` condition and removes no emptied folder. Its change to `📡️feed.test.ts` is its own new contract.
- `publishing-holds-a-broken-file-stage` does not repair the shared-generation red: `startVerdictV1` still adopts an exact door. It is MOVED, and its trampoline text would take back live's admission mode.

## ❓️ Left open, each needs a decision or a native change

- **lane-store-closure.** `typecheckCacheDirectoryV1` must move to a leaf outside `🔬️typecheck/`. Its setting `cache` is also read by `📋️plan/🦀️.rs`, so the clean move (leaf with its own `🔣️.json`) changes Rust.
- **affected, real checkout.** `🎯️affected/🟦️.ts` now has 42 importers (limit 40), so it selects the suite `build:build-test-file`, 170 files, above the limit of 64: `test-file --affected` refuses a change to this module. Split the suite, fall back to a ranked selection for a widely imported module, or pick another module in the test. Not changed.
- **typecheck `AMBIENT LAW`.** Its missing groups are exactly those whose folders are links in the light copy; with all of the framework cloned it ran past 240 s. Only an official run can say.
- `🏛️sealed/🧬️schema/🔣️.json` still says an exact-current command requires a new capture (stale prose).

## 📋️ Official runs owed

Every staged test file above with its stage (`repo stage test`), plus on live: `typecheck` (`AMBIENT LAW`), `root-command`, `fleet-collect`, and the `ps`-dependent files of any earlier copy run.
