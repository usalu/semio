# Native work for the program after the next: the sealed code


## FIRST: take nothing without the holds
The updater (`🏃️daemon/🔄️update/🦀️.rs`, called by `Ports::check` in `🛡️fleet/🦀️.rs`) takes a sealed binary whose digest equals the sources in the folder, without approval and without asking `native` or `self-reinstall`. Way 1 (`🛟️supervise`) asks them already. Rule: both ways ask the same function; unreadable holds count as held; a withdrawn binary is refused in its sealed copy too. Tests: held, released for this machine, released for another, file missing, withdrawn. Reasons: `one-machine-only.md`. If case 3 of the trial (the new program goes back to an older sealed one) is red, this rule moves into the present version.

## Read the policy schema once, not on every call

29 December, sampled in a debug build: `echo_revert_window_seconds()` parses the whole 202 KB tiers schema for every published file, about 85 % of a send. 17 functions of `🎣️tiers/🦀️.rs` parse it on every call (21 places in the file parse it; the rest keep the value): `event_daemon_policy`, `echo_revert_window_seconds`, `stale_base_slack_seconds`, `stale_base_floor_milliseconds`, `blind_put_policy`, `kept_clash_older_policy`, `kept_reapply_mode`, `ring_const`, `stale_writer_grace_seconds`, `baseless_put_policy`, `stale_writer_comparable_bytes`, `rejudge_policy`, `drift_audit_policy`, `publish_policy`, `retirement_policy`, `held_reassert_per_turn`, `catch_up_stage`. To do: keep each value (read once), with a test that counts the reads.

## Memory of paths and digests (aim: the whole process under 2 GB)

29 December, estimated by reading (201,000 paths, about 620,000 events at 506 bytes a line, 609,000 contents, average path 158 bytes): kept journal index about 200 MB (rows 105 to 130, path keys 48, content set 17), manifest 80, register 90, lineage 85, bases 55, rings about 60. The same path text is a key in six of them (about 215 MB) and every digest is a 64-character `String` (about 100 bytes instead of 32). To do: one path table with numbers as keys, digests as `[u8; 32]`, stamps as numbers. These structures explain well under 1 GB of the 3.5 to 4.3 GB measured today; measure before building (walk list, state snapshot copy, allocator retention).

## First: walk the committed history once per commit, with progress

29 December. The candidate only moves today's question (`git log --name-only -- <names>`) into a thread without a time limit; it repeats per new commit and shows no progress. To build: one `git log --raw` walk per tip off the loop (paths and blob ids from the same tree comparisons), read as a stream (on the hub over 86 MB), kept on disk by tip (only `old..new` is walked for a new one, a half-written result is none), with "n % done" on the held files. Estimate: 200 to 220 lines of program, about 100 of tests, about 2 hours and one compile.

29 December 2026. Only noted; nothing of it is built. The script side of the first point is the stage `code-cleanup-renames-first-stage`.

1. **Rename before delete** in `prune_store` (`🔁️replica/🛟️supervisor/🔏️code/🦀️.rs:161`) and in `prune_keeping` (`:119`): rename to a `.tmp-prune-` name, set its time to now, then delete. A rename that finds the folder gone was won by another machine. Count what could not be removed and tell it once per pass (`share_code`, `🏃️daemon/🛟️supervise/🦀️.rs:142` and `:273`, drops it today). The words and the prefix are `CodePrunePolicy` of the resilience schema; the vectors are `🛡️resilience/🧪️tests/🧫️fixtures/🧹️code-prune.json`.
2. **Notes of use:** the native prunes must keep a local copy that a living process runs from (`CodeUse`, `.cache/f/k/use/`, from `relay-room-and-sealed-code-stage`).
3. **A bound on `publish`** (`🔏️code/🦀️.rs:144`). Asked for together with the two above; not studied here.

The store's leftovers are made where the pruning runs. The hub runs the native program, and by its attestations so do most workers, so the script stage alone is unlikely to stop new folders without a seal.

## `core.fsmonitor`: the sync stops writing it (from lean-builds, 29 December)
Today `normaliseGitConfigV1` (`🌿️git/🟦️.ts`, list `wanted`) and its twin `🌿️git/🩹️heal/🦀️.rs:77` set `core.fsmonitor=true` on macOS and Windows and overwrite any other value. On the hub macOS loses file events, git waits for marker files that never come: `git status` took 16 s without the monitor, 46 s and over 200 s with it. Where nothing is lost the monitor helped (27 s to 7 s).
Rule: the sync does not write this key any more, neither true nor false. A value that stands there stays, whoever set it. The `true` that we wrote on every machine is taken out once by hand during the rollout, after the user's decision, not by code. The sync's own git calls keep switching it off for themselves.
Tests: no key, true, false, each unchanged after a heal.

## The walk takes recently touched folders first
A lost event is found only by the walk of the whole tree. On the hub that is up to about 25 minutes, on a machine with long turns almost two days (m18: 2,000 of 533,000 paths a turn).

## Noted from the tests of 29 December, not for this version
- An order for a reset that is taken away while the program runs: the finding `rebaseline-at-risk` is never resolved without a confirmation, publishing stays blocked until a restart. It should be resolved when the marker is gone.
- A half-done reset (m08: register partly rebuilt) has no test. By reading, follow fills the missing files and the old work is kept.
- The number of kept old files is not in the attestation; it can be read only on the machine.
- Three child processes without a limit of their own: the guard's `git ls-files`, the tool-check runner, `git merge-file` in the landing.
- The test helper `git(...)` in the daemon's `📮️.rs` runs with git's file monitor on.

## The author is told when a version is set aside
Today and in the present candidate a refused edit goes to `.cache/f/lost`, into the conflict ledger and as a `stale-base-write` finding into `stale-writes.jsonl`, which the blocker reporter folds. Nobody writes to the author. Wanted: one message per file through the agent mesh of the machine where the edit was made, with the file, whose version is live now, the path of the copy, and how to merge; at most one per file and hour; both languages. It can be done outside the native program, by the sidecar that reads `stale-writes.jsonl` already (`📣️stale-report`), so it need not wait for a new sync program.

## The head can be the author's own earlier text
m18, 29 December, 09:17: the hub had landed files for their author; the author's next edits had lost their base and looked like puts over a foreign head, though they were the next version. The present candidate holds them (safe, but a needless question). Rule: a head whose content this machine held at that path before is the base of what lies there now. Tests: head equal to an earlier local text, head equal to a text this machine never held, both with the edit older and younger than an hour.

## A manifest without its lock line (arrival pass on the hub, TypeScript)
29 December, 08:18: a `Cargo.toml` got two dependencies, the root `Cargo.lock` did not; every `--locked` build failed until 10:39. Within a minute after a `Cargo.toml` of a workspace arrives, compare its dependencies with the lock and name both files and the author. Working draft: `~/.local/share/semio/unsealed-2026-12-29/lock-check.ts`.

## A correct base proves nothing about the order
29 December, m18: 15 edits written before live's version went out naming that version as their base, because the register had taken the base from the arriving version while the file was kept. One broke every action in the store worker for 47 minutes. A kept file must keep the base it was written on; a put whose file is older than its named base is shown to its author. Test: kept file, newer head arrives, later sending: base is the old one, never the head.

## `repo replica confirm` wants the number it approves
Near miss on 29 December, 10:55: somebody called it like a check; without a path it would have approved about 300 paused deletions of the hub. Rule: without `--deletions=<n>` it only shows what waits (count, the first ten, since when, by whom held) and changes nothing; with another number than what waits it refuses; the approval holds for exactly the list that was shown. The same for the confirmation of a reset: its order already carries the count, the command must ask for it.

## The installed `repo` asks the holds before it starts anything in the background
29 December, 10:39 to 10:54: one direct call on the hub made the installed program start `repo run repo-mcp:install` six times; each ended only because memory was short. By reading, the install itself would have refused at its first step. But the program that STARTS it (`⌨️command/🛂️admission/🔁️reinstall`) knows no hold. Rule: before the background flight it reads `holds.json` of the checkout; `self-reinstall` or `native` held for this machine, or unreadable: no flight, one line that says why, nothing written. The variable `SEMIO_REPO_SELF_REINSTALL=off` stays as a second brake. Tests: held, released, unreadable, no checkout.

## "Live" events are judged by what the walks find, not by one marker file
**Measured by lean-builds, 29 December, g1-m10:** 237 of 240 file changes were not reported within 15 s; three minutes later the sync there called its event source "live". It proves the source with ONE marker file below `.git/objects` about once a minute, and only two misses in a row count as dead (`🏃️daemon/📡️tiers/🦀️.rs`, `🎣️tiers`). "Live" switches it from the quick look at recently written folders (`recentProvingMilliseconds`, 1.5 s) to the slow one (`recentLiveMilliseconds`, 30 s).
**Rule:** every look that finds an edit no event had named counts it as unreported, if the file is older than the time an event normally needs. One such find makes the source "unreliable": the quick look stays on, and the whole walk goes on at its quick pace. It is "live" again only after N looks in a row (proposal: 10) that found nothing unreported AND at least one edit that WAS reported; quiet time proves nothing. The marker file stays as the test for a source that is entirely dead. The attestation shows the state with the share of unreported edits of the last hour, so that the fleet sees it.
**Tests, first on paper:**
| Case | Today | Wanted |
|---|---|---|
| marker reported, 3 of 240 edits reported | live, slow look (**red**) | unreliable, quick look |
| marker reported, all edits reported | live | live |
| unreliable, then 10 looks without any edit at all | live | still unreliable |
| unreliable, then 10 looks, 5 edits, all reported | live | live |
| the edit is younger than the usual delay when the look comes | | not counted |
| the program writes the file itself (an apply) | | not counted |
| marker missed twice | dead | dead |
Vectors for the pure verdict (`eventSourceVerdict`: marker misses, unreported finds, reported finds, looks since), Python oracle, one daemon test with a watcher that drops 237 of 240 events.
