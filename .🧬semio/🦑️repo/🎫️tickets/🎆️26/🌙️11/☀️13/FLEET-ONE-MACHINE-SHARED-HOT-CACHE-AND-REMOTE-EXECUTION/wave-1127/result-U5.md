ready to land: /Users/ueli/semio-wave-sp/1203/U5/stage

# U5 (1203) Rust land gate: honest fault verdict, signal capture, bounded local start (L1 absorbed)

## 1. Why "0 failing crates" is followed by "rust: FAILED"
`rustGateV1.runGroup` prints `group.done ... {found.size} failing crates` where `found` is only what `brokenParseCargoV1` could attribute to a crate. A cargo that exits non-zero without a parsable `level:"error"` compiler message (exit code 1 from a killed process, a build script, cargo itself, a disk or resolver fault) lands in `faults`, becomes the verdict row `(cargo)` with role `touched`, and is rendered with `failure.touched` = "the changed crate does not compile". So H388f3 (2470 s, `exit 1`) was a cargo fault shown as "done, 0 failing crates" plus "the changed crate does not compile"; the cause was hidden because the tail was "the last six lines matching /error|failed/", which on a JSON run are compiler-message/artifact lines, then cut to 300-400 chars. The child's `close(code)` also mapped a signal death (`code === null`, watchdog/OOM kill after 40 minutes under load 60-70) to a plain `exit 1`.
Live repro (same overlay, same command): see section 3; the real failing line of the old run is not recoverable (output was never kept).

Fixes (rust-change/gate, texts, policy):
- `rustTailV1`: plain cargo lines first (progress lines dropped, last 4), then the first 2 error-level compiler messages (also "error: internal compiler error"), each cut to `gate.tailLineCharacters` (160).
- `rustSpawnV1` returns the `signal` of a killed child; the fault names it (`exit 1 (SIGKILL)`).
- New typed texts en/de: `group.faulted` (replaces "done, 0 failing crates" when exit != 0 and nothing named), `failure.fault` (replaces "changed crate does not compile" for the `(cargo)` row), `dependents.skipped.fault`.
- Tests (touched file `rust-change/tests/🟦️.ts`, 2 new tests, en+de): long warning lines + cargo's last lines -> tail keeps the cargo line; no "0 failing crates" / "does not compile" for a fault; signal reported from a fake local and from a real child that `kill -9`s itself.

## 2. Why 41 min for one body-only crate (measured)
- H484 is live (surface digest omits bodies; f3 run printed "1 touched crates, 0 dependents under check (touched)"): the crate set is already minimal, one crate, `cargo check --keep-going --tests`, shared store, prototype configuration. Nothing more to narrow.
- Real run of the exact gate command in the H388f3 overlay (log `T/🗑️generated/U5/repro-f3.err`, started 14:13, load 55-75): 
  - 13 min before cargo starts: the `repo` tool boots cold in the overlay root (build:implementation-source, source.inventory.imports, source admission; 3 GB RSS, `framework/ui/styling` generator rerun). This is paid by every gate group in every fresh overlay.
  - then `repo cargo`: "no fleet closure record for this request yet (none)" (fleet cache endpoint unreachable, as in the land log), "1 of 10 cores admitted: the host cannot carry more right now"; units are looked up one by one into the lane `.cache/b/r/m/u/l/p9c8bd0/t-ce555540`; 156 compiler artifacts in the first 13 min of cargo (about 12 units/min, 2874 compiler messages = 13 MB of JSON, 0 errors so far), so the `--tests` closure of the crate (several hundred units) is the 41 min. The run was still going at 14:39; it stays in `T/🗑️generated/U5/repro-f3.jsonl` and `.err` (pid 12453, mine) and shows the real exit.
  So the cost is overlay cold boot plus cold per-request unit lookup at 1 admitted core, not scope size. Levers not in this stage (separate lane, owners of the repo tool and the unit cache): (a) run the gate's `repo cargo` from the live warm door with `--manifest-path` into the overlay, or reuse one overlay root per gate worker so the implementation digest is memoised; (b) a closure record that survives an unreachable fleet endpoint (local-only publish/read); (c) the gate should not start cargo at 1 admitted core: wait or fail as unverified instead of burning 40 min.

## 3. Stacked L1 (H388g2)
Stage contains L1's four files unchanged as base (`rust-change/gate`, `tests`, `🔣️.json`, `texts/🔣️.json`; bases verified equal to live: gate e34eac8f, tests 485fdfd5, policy d03bae56, texts 1bc06eb8) plus the U5 edits on top: bounded local start under a capacity grant, typed `group.capacity-wait` / `group.capacity-expired`. The H388g2 queue line is removed.

## Proof
`bun test` of `rust-change/🧪️tests/🟦️.ts` from a mirror overlay (live tree with only rust-change replaced by live+stage, `/Users/ueli/semio-wave-sp/1203/U5/mirror.sh`): 19 pass, 1 fail; the failure (`cargo metadata ... --offline` in a scratch dir) failed identically before any edit (environment, not touched). Stage-restricted tsc on gate + tests: `tsc` over gate + tests: 0 errors in rust-change (2 pre-existing errors in `build/🧭️invocation/🛰️plan/🟦️.ts`, peer file, unrelated).
