# Lane FLW result (12/12 01:59-02:45): fleet adoption watch after install flight 56

Samples: 01:59, 02:12, 02:22, 02:32, 02:42 (probe `🗑️generated/flw/probe.py`, `cur.py`; `t*.txt`, `cur*.json`; the loop keeps writing t5 02:53 and t6 03:03). Target: code snapshot `b812b6fcf12b` (pinned), native source digest `bea252ed7e7e`, boot v24. "Adopted" = attest `code`/`daemonDigest` is one of those. Boot version is NOT in the store (only the local `state.json`/`entry.json`); only `g1-server` is known (v24).

## Result: 1 of 20 adopted (g1-server). 0 workers adopted in 44 min; no new faults appeared.

| Origin | code (attest) | incoming | worktree files | retired | ready.json | Verdict / cause |
|---|---|---|---|---|---|---|
| g1-server | bea252ed7e7e | 2 | 349k | no | - | adopted (daemon self-restarted 01:57) |
| m02 | 5b809c526004 (old native bin) | 477459 | 426k | yes | backoff workspace, stage-failed vitest/config closure | alive, replica frozen; needs boot install |
| m03 | c0d5b3c084fa (old native bin) | 145915 | 875k | yes | waiting repo-mcp replica-catching-up | alive, frozen at 145915 for 44 min; needs boot install |
| m05 (Win) | 725981cf738b | 0 | 398k | yes | running native | alive, applies; no Windows native record exists, needs one Windows `repo-mcp:install` |
| m08 | 5b809c526004 | 692682 | 2.8k | yes | waiting workspace replica-stalled | frozen; needs boot install |
| m10 | 5b809c526004 | 812923 | 9.8k | yes | backoff repo-mcp EACCES | directed restart 01:36 restarted the same old binary; needs boot install (+chmod line) |
| m11 | 9f45a6f9e1b0 (old TS snapshot) | 785342 | 116k | yes | backoff repo-mcp (working 0m) | alive, frozen, old boot; needs boot install |
| m14 | 5b809c526004 | 489789 | 123k | yes | waiting native catching-up | frozen; needs boot install |
| m15 | 5b809c526004 | 855576 | 246k | yes | ready repo-mcp (1.5 d old) | attest refreshed only every ~90 min; needs boot install (+mesh sshd) |
| m16 | 5b809c526004 | 761897 | 207k | yes | waiting, disk-collecting (0.5 GiB free) | frozen; disk first, then boot install |
| m18 | 5b809c526004 | 852937 | 114k | yes | ready repo-mcp exit 143 | directed restart 01:36 no effect; needs boot install |
| m01, m06, m07, m12 | 2bbbba111, 0e1a331a, 6facc5e3, a00bffd5 | 306k/399k/175k/343k | | m12 yes | stale 17-34 h | offline; operator power-on, then boot install |
| m04, m13, m17, m19 | ed20f2eb, 508ed0d1, 67b1f3b6, 7cd93c71 | 0/0/14k/0 | | m17 yes | stale 8-150 h | offline; operator (m17 disk+swap first) |
| m09 | - | - | - | - | no record ever | operator, first launch/consent |

Retired workers (retired.json): m02, m03, m05, m08, m10, m11, m12, m14, m15, m16, m17, m18. None attests <=200 incoming (lowest 145915 on m03, m17 14071), so none was un-retired.

## Why nothing adopts (diagnosed from store records)
1. The nine alive workers (m02, m03, m08, m10, m11, m14, m16, m18 + m05) refresh `attest.json` every few seconds, but the numbers in it do not move: `queue.incoming` and every replica cursor are byte-identical across all five samples (44 min). Their followers are latched (m18 `replica-errors.json` "Store call refused: an earlier store call did not return within its deadline"; m08 "none applied for 50 min").
2. Seven of them run the sealed NATIVE binary snapshot `5b809c526004` (`bin/repo-darwin-aarch64`, sealed 12/11 14:03). That binary has no native-upgrade duty (WNB) and no timer snapshot upgrade (SUP); their entry/boot is older than v22, and the boot comes only from their own worktree (`maintainEntryV1` copies from the worktree's module), which is 0.3-99 % replicated and frozen. A directed restart (what `heal-g1-server` orders; m10/m18 answered at 01:36, `restarted`) only restarts the same old boot + same old binary: boot <= v21 starts `native/repo` when its gate passes. Hence code and daemon digest stay `5b809c526004`.
3. The 300 s timers (TS `upgradeNative`/`upgradeToSnapshot`, Rust `Supervision::tick`) exist only in code these machines do not run. This is not a platform mismatch (the record is darwin-aarch64, the workers are macOS), not a failed self-check, not a retired-gate: it is a chicken-and-egg of old binary + frozen replica. It cannot be solved by anything that rides the replica.
4. What reaches them without the replica is the store: the pinned snapshot holds the full boot program (boot.mjs/.sh/.ps1 v24, 2652 files) and `installV1` installs from its own directory, so an operator `node <snapshot>/.../🥾️entry/🟨️.mjs install --worktree <wt> --store <store>` works with an incomplete worktree.

## Done
- Source: boot v25 `adoptNativeV1` (`🔁️replica/🥾️entry/🟨️.mjs`, `.d.mts`): each boot cycle, for an `auto` engine with an installed binary, the newest binary of the store for this platform is staged by the existing rule (`upgradeNativeFromStoreV1`: payload sha, self-check, source digest, never a downgrade), BEFORE the daemon starts. Reason: v24 consulted the store only when `native/repo` was missing and skipped the gate entirely once a pass existed, so a worker whose own daemon cannot run the timer (old binary, latched supervision) was never brought forward even by `heal-g1-server`'s directed restarts. With v25 any restart (directive, crash, reboot) of a machine that has a v25 boot adopts the fleet binary. No twin needed (boot is JS; the Rust twin of the staging, `upgrade_from_store`, already exists).
- Test: new `🧪️tests/🟦️.ts` case (adopt: none without store / `script` / `rust` engine, staged for `auto`, binary content replaced); `repo test-file` entry tests 39/39 pass (204 s).
- `operator-actions-1211.md`: added the exact per-machine command (install boot from the pinned snapshot), the `mv native/repo` step for boot v24, and the Windows line.

## Not done / caveats
- Nobody adopted, so the adoption path (timers) is not proven end to end on a worker; only the g1-server install + store records are verified. Boot v25 reaches machines only through the next install flight (+ operator install on the frozen ones); until that flight the snapshot b812b6fc carries v24 (works with the `mv native/repo` step).
- Not run: typecheck of `🟨️.d.mts` pairing beyond the test run, a live shim restart with the new cycle step, Windows.
- Un-retiring: not done (none <=200).
- Boot version per worker is invisible in the store; consider publishing `bootVersion` in `attest.json` (schema + TS/Rust record twins), not done here.

INSTALL REQUEST (FLW): boot program v25 (`🔁️replica/🥾️entry/🟨️.mjs` + `.d.mts`), then `bun nat-publish-code.ts --pin`.
