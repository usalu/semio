# 🛑️ kill-guard — tree kills only through the signal guard

`bash apply.sh --apply` (without `--apply`: check only). Files: `files.list`.

## What changes

- `killJobTreeV1`, `terminateServeTreeV1`, `signalSidecarTreeV1` go through `deliverGuardedTreeSignalV1`; `killProcessTreeV1` goes through `deliverGuardedSignalV1` per row.
- Refused, journaled and reported (en, de) with a code: not an integer, 0, 1, negative (`pid-reserved`), the sender (`self`), its parent or any ancestor (`ancestor`), a group of its ancestry (`group-own`).
- A group is signalled only when `pid` leads it or is already gone; a member of another group is signalled alone. The minimal door refuses such a group (`group-not-leader`, new code).
- Windows: the same id checks before `taskkill`.
- Unreadable process table: `pid` alone, never a group.
- A tree kill of a group now reads the process table once (`ps`) and writes the kill journal.

## Tested (clone, Bun, not type-checked)

kill-tree 5/0 (injected port, no real signal), guard 10/0, identity 8/0, taskkill 6/0, spare 2/0, job-limits 16/0, serve 7/0, sidecars 33/0, stall 14/0, holder-idle 2/0. `ask-first` runs 0 tests on this Mac. Not run: Windows.

## Still unguarded (not in this patch), worst first

The full scan is in `places.txt` (all `kill` / `killpg` / `taskkill` lines outside tests).

1. mesh `meshRestartReadyV1` (`…/🕸️mesh/🟨️.mjs`, its `signal`): pid from `ready.json` or the agent record, checked `>0` only; pid 1 passes `holderBornByV1`, then `kill(-1)`. That file changed during the scan (someone is editing it).
2. resident `signalProcessTreeV1` (`…/👷️slice-pool/🧹️reap/🟨️.mjs`): `[-pid, pid]` without any check.
3. Rust `…/🧷️sidecars/🚀️slots/🦀️.rs` `send::signal`: `kill(-(pid as i32))` from a `u64`, no `>1` check (only `holder_proven`).
4. Rust `…/🪓️termination/🦀️.rs` and `🎟️admitted/🐧️unix/🦀️.rs`: `group > 0`, so group 1 becomes `kill(-1)`; `📜️run-record/🦀️.rs` `kill(-pid, …)`.
5. Shell hold sentinel (`🧹️session/🦀️.rs`): `kill -s TERM -- "-$1"`, the group is checked by the caller only.
6. pid from a file, single process: resident `abandonServiceV1` and `repo resident stop`, `daemons.terminate` (age-checked).
7. `-child.pid` of an own detached child (contract-capture, goal-gate, bootstrap, exec, bazel runner, conformance, read-oracle, dependency-heal, launcher install): low risk, an absent id gives `NaN`, which throws.
