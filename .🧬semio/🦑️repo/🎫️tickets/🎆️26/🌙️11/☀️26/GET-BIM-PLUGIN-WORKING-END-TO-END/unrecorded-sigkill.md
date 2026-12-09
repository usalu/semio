# Unrecorded SIGKILL (exit 137) of long-running `repo` processes

## Result

The sender of all five deaths is the **host memory warden** (`warden` of `host-capacity`), cancelling at level `danger`
(`swap-ceiling` or `suspended-compressed` trigger) with the cancel signal of the kind (`SIGKILL` for `bun-eval`,
`pool-child`, `granted`). The warden did record every cancel, but where nobody looked:

| Death | When (PST) | Warden alarm (`alarms.jsonl`, `cancelled/<pid>.*.json`) |
| --- | --- | --- |
| activation run 8 (`infra-activate-react8.log`, 137 after ~263 s in `graph.host.connect`) | 2026-12-07 03:45:08 | `cancel danger swap-ceiling`, pid 2865, kind `bun-eval`, command `... --semio-role=door repo run @semio-tech/framework-os-dev:activate-bim-react-prototype --lang=en`, started 03:40:07. The log's last write is 03:45:13. |
| fleet replica daemon (`~/Library/Application Support/semio/fleet/entry/state.json`, attempt `exit 137` at 03:45:12) | 2026-12-07 03:45:08 | same tick: `granted` pid 27858 (the replica supervisor, 2061 MB), plus `bun-eval` 13862 (below it), `bun-eval` 2865 (run 8), `pool-child` 13398 (graph inference), `foreign-git-read` 14056 |
| `gest-run17` (`repository:command was killed by SIGKILL`) | 03:44:21 | `cancel danger suspended-compressed`, pid 4898, the `repo cargo test -p semio-s-artifact-bim-model-gestures-tests` door; the death note of that log already names it ("by the host memory warden (cancel, alarm 4898...") |
| `gest-run15` | 2026-12-06 13:48:24 (log ends 13:48:44, crash-report wait) | `cancel danger suspended-compressed`, pids 56907 and 78529 (`bun-eval`) |
| `r2-examples2` (edit-health gate) | 2026-12-06 10:40:37 | `cancel danger suspended-compressed`, pids 60762 and 61484 (`bun-eval`) |
| `native-build` | 2026-12-06 21:00:15 | `cancel danger suspended-compressed`, pids 5488 and 60182 (`bun-eval`) |

The log mtime equals the alarm time to the second in three of the cases and lies within the 20 s crash-report wait in
the others. `exit 137` of the fleet daemon without a `(killed)` reason in `state.json` means the supervisor
(`boot.mjs`) did not send it (its own SIGKILL paths set `killed`); the warden's `granted` cancel of pid 27858 is the
sender. `log show` has no jetsam line because the kernel did not kill anything: the warden's own `kill(2)` did.

The five 2026-12-06 and 2026-12-07 cancels are the 109 `danger` cancels of the 744 alarms since 2026-12-06 06:29.
`pmset -g log` shows no sleep or wake near any of the five times, so the deadline-after-wake theory is out.

## Why nobody found it

1. A SIGKILLed door cannot print anything and has no parent that reports its death. The shell that started it only
   sees `137`. The death note of an owned execution names the warden only when the dead pid is the one the warden
   cancelled (that is why `gest-run17` has it and run 8 has not).
2. `repo capacity status` printed only the single newest alarm as "last action". A later `suspend` or `resume`
   (the warden runs these every few seconds on this host) hid every cancel. The counter `cancelled 13` was the only
   trace.
3. The warden loop signalled through a bare `process.kill`, outside the shared kill journal
   (`$TMPDIR/semio-repo/<uid>/stop-requests`), so `killSenderV1` found nothing for a descendant killed with the tree,
   and the journal was pruned after 30 minutes.

## Other senders (approach 1)

`🔭️raw-senders/files.txt` lists the source files that still signal outside the recorder (159 after this change).
Findings per owner that could have killed a long run:

- Fleet entry `boot.sh`: only `kill -TERM` of its child and `sleep`; `boot.mjs` sends SIGKILL after a silent watchdog, a
  blocked loop (>=120 s), not ready after 900 s or no stop within 20 s, always setting `killed` and writing it to
  `state.json` attempts and its log. Not a sender here.
- Shared-worktree replica, journal, operations: no signal sender (only a comment on `kill -9` leftovers).
- Lease/holder watchdogs, `reaper`, orphan sweeps, door/session reapers: still in `files.txt`; none matches a time of the
  five deaths (no cancel by pid and nothing else in `state.json`, the scheduler records or `log show`).
- `warden/pause` (Rust) sends SIGSTOP/SIGCONT only.

## Fix

1. `sendRecordedSignalV1(pid, signal, reason)` in `termination`: notes sender pid and command, target (a negative pid
   is a group), signal and reason in the shared kill journal before it signals; `SIGSTOP`/`SIGCONT` are not noted.
2. Warden loop: every signal it sends goes through that helper, with the reason
   `warden-cancel <alarm id> <reason>/<trigger> <kind> root <pid>` for each pid of the tree, and
   `warden-cancel escalation ...` for the SIGKILL after a SIGTERM grace. The loop left `files.txt`.
3. The journal keeps 24 h (`killJournalRetentionMilliseconds`, was 30 min).
4. `repo capacity status` prints the **last cancel** (newest cancel alarm of the last 24 h, with its age and pid) and a
   **kill journal** line (count and newest five records), in English or German, and `--json` carries both
   (`lastCancel`, `kills`).

## Tests

- `death-note/🧪️tests`: kill-journal vectors (`🧫️kill-journal/cases.json`, `expected.json`) checked against the Python
  oracle `🐍️.py`, retention and ordering of the journal, signals that are no kills.
- `termination/🧪️tests`: `sendRecordedSignalV1` note before signal, stop signals unnoted, gone pid, failing store,
  a real child.
- `warden/🧪️tests`: status lines with and without a last cancel, both languages, no warden running; the mounted loop
  test asserts every SIGKILL of the ladder carries `warden-cancel <alarm id> ... root <pid>` and
  `readHostWardenLastCancelV1`.
- `🔭️raw-senders`: the loop file is removed from the list (the list only shrinks).

## Follow-up round (coordinator)

1. **Infrastructure is never a victim.** Root cause of the replica daemon kill: `grantedWardenSubjectsV1` turned every grant holder that was no subject into a `granted` subject, so the daemon (pid 27858, grant 3584 MB) became a victim although the `Never` table names `🔁️replica/`. Fixed at the owner: a grant holder that matches `Never` or `Services` (replica daemon, fleet boot entry, warden, sidecar roles, remote execution, graph service, MCP servers) makes no subject; the grant still shelters the children. Subjects with the claim `infrastructure` now also have `canCancel:false`, are excluded from the danger victims in `decideHostMemorySafetyV1` and no longer a last resort in the guard ladder. Vectors: `protected.test.ts` (danger tick with only infrastructure ends and pauses nothing; grants of the replica daemon, graph service and warden make no subject), memory-safety fixture and the guard fixture `graph service is never cancelled at danger` regenerated from the Python oracles (the oracles changed first).
2. **Floor test** derives its expectation from `🔣️policy.json` (`floorBasisPoints`, minimum, maximum).
3. **Raw senders.** The 21 new files are genuine senders (each cancels a child it spawned: `child.kill()` in Rust command crates, the wgpu pipe `kill(pid, SIGKILL)`, `abandonServiceV1`, the snapshot-queue and test-file prerequisite stops); migrating them needs the kill-record crate as a dependency of 20 crates, which means a cargo rebuild of each, so they are listed for now. The warden `⏸️pause/🦀️.rs` match is the `child.kill()` of a test guard, not a production sender. Pauses of the warden are now journaled: `SIGSTOP` is noted with `warden-pause <alarm> ...`, only `SIGCONT` is not.
4. **One victim ranking, critical work paused first.** Danger now ranks: not build-critical (`capCritical`, the slice worker) before critical, then suspended first, then the least sunk progress (elapsed time), then the largest footprint; tiny footprints stay sheltered. A critical subject that can be paused is paused, and is ended only when it still sits suspended above the line on a later tick (the existing brief-suspension rule). Under `swap-churn` whose swap is not ours (owned nonresident memory below `memoryChurnManagedShareBasisPoints`, 2500, of the swap in use; also at `swap-ceiling`, never at real swap exhaustion) nothing is ended and only what can be paused is paused. Six new vectors in `🪓️memory-safety/🔣️.json`, generated by `🐍️.py`.

Verification so far was done with direct `bun test` runs (warden suite 82 pass, memory-safety suite 10 pass, death-note, journal, status and partial tests pass). The repo `test-file` run of the same set and the promotion are held until the activation window is released.

## Not changed

The warden kills a waiting door (258 MB) at `swap-ceiling` although killing it frees little. Whether a door that waits
at the capacity gate should be spared or asked (SIGTERM, so it can print and exit 75 for a requeue) is a policy
decision about victim choice, not an attribution defect, and is left for its own ticket.

## Rust Kill Migration (Design Only)

Staged, uncompiled, in `rust-kill-migration/`: `termination-🦀️.rs` (shared `kill_child` with journal test), `migrate.py` (dry run lists 21 files, `--apply` rewrites call sites and adds the crate dependency), `design.md` (dependency honesty, manual cases, verification order). Applies after cargo builds are released.

## Run 13 Door Root Kill (Round Three)

Run 13's door root (bun-eval 26139, 340 MB inside a 512 MB grant) was ended at the swap ceiling. Causes at the owner:

- The managed-share rule summed the footprint of every subject (resident memory of running subjects, because only suspended subjects carry a nonresident probe) and compared it with the swap alone. The live probe `compressedOwnedMegabytes` was 631 MB of 8581 MB backing (compressed 6121 plus swap 2460), about 7 percent, so the work was unmanaged. Fix: the law now uses `host.compressedOwnedMegabytes` against compressed plus swap; without it, the sum of the subjects' nonresident probes when all exist; otherwise the share is unknown and only pausing happens, never ending (exhaustion still ends).
- The door claim (`repo-door`) never carried `infrastructure`, and expires after the pre-ticket hold. Fix: `markWardenDoorsV1` marks every process started with `--semio-role=door` as `door:true, canCancel:false` in the loop before claims; the law's eligible set excludes door roots; the door may be paused, only descendants are ended and only when the managed share is high or the swap is exhausted.
- Vectors: run 13's exact tick, a missing probe, a door root with a high managed share; seven older vectors that relied on the old fallback got an explicit managed share; the panic replay fixture was regenerated by the oracle.

## Run 14 Pool-Child Cancels (Round Four)

At 09:53:40 and 09:53:42 the warden cancelled two pool-children under swap-churn at warn pressure (3.5 to 4 GB available, 159 MB/s) one to two seconds after it had suspended them at 09:53:38. The pause worked (swap-out fell from 1024 to 159 MB/s) but turned their resident memory into compressed memory, which the probe then counted as ours, so the managed share passed 25 percent and the law ended them. Fix in the tree (not yet promoted), final form without a time window: at the swap-churn trigger a suspended subject is never ended (a paused subject produces no churn), only true swap exhaustion ends it; and the nonresident memory of suspended subjects is subtracted from the managed share (relieved, not active), so pausing can never raise the share. The separate `suspended-compressed` rule (a subject held compressed beyond `memorySuspendBriefSeconds`) is unchanged. Handover test: `🧪️tests/🤝️handover/🟦️.test.ts` (journals of all dead predecessors are resumed, a live owner's is kept, a recycled pid is not signalled); an orderly exit of the old warden already resumes every recorded process. Vector: run 14 tick, high managed share, two subjects suspended 2 s. Direct bun over the warden tests: 77 pass.

Final principle (coordinator, same day): a suspended subject is relief, never a victim. The `suspended-compressed` trigger and `memorySuspendBriefSeconds` are removed (schema, law, oracle, tests). A suspended subject is ended only when the host is dire (swap exhausted, or available memory below the danger line), by the unified ranking, never a door. Vectors changed on purpose: four suspended-brief vectors renamed and re-expected, the panic replay now ends one suspended subject per tick (unless growing) instead of all at once. Direct bun over the warden tests: 78 pass.
