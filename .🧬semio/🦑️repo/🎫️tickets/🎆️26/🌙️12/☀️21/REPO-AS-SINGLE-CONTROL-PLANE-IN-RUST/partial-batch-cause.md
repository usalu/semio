# 🧩️ Importers without their modules: cause and fix

Read from the journals, attestations and the build binaries; nothing was written to the store, the daemon or the switch.

## What happened on g1-m03 (2026-12-22)

- Its daemon restarted at about 05:49, the watcher went live 05:50:26 with no missed events.
- 05:52–06:01 it published 75 events; the change set of 05:59:31–06:01:06 has 67 members: 66 changes to tracked files and **1** new file.
- 53 new files that those changes import were never published by g1-m03. g1-server hand-landed them at 06:10 and 06:57 (ledger rows "missing half").
- The set is complete (67 of 67): the new files were never part of it. Switching sync off did not cut it.

## Cause

A new path (no base, not in the manifest) is checked before its first publication: "did any commit ever hold this path?" (`committed_paths`, `📮️publish/🦀️.rs`). It runs `git log --name-only` over the whole line within `replayTimeoutMilliseconds` = 10000. On this repository (794 commits) that command takes **14 s** with warm cache on this Mac and prints 297 MB. The check then answers `Error`, and the path is requeued **without any notice** (`Err(_) => { report.retry.push(..); continue; }`), every round, for as long as git is that slow. A changed file has a base and never passes this gate. So importers leave and new modules stay.

g1-m03 runs the binary `fb1d489b…` (seal e13d499a of 12-21), which is this Mac's running binary; it contains this gate.

Fit of the evidence: the 4 new files that did leave at 05:55 did so before the load of 06:00; the 1 new file of 06:00 had an older delete entry, which skips the gate. **Not proven**: g1-m03 keeps no record of the retries. A run with the time budget set to zero reproduces it by construction; that test is step 1 below.

Ruled out: the 64-path limit (only for paths that are in committed history; these are not), the switch (the set is complete), refusal rules (nothing recorded, and g1-server's copies with the same bytes were accepted), a missed watcher event (0 misses; files made before 05:50 would however only be found by a tree walk, and g1-m03 had completed **0** walks in 20 minutes — a second, independent way to the same result).

## Proof

Shared red test before the fix: with the history query out of time, the new module was requeued with no record anywhere (`a_new_file_waits_visibly_…`, engine tests).

## What is built (TypeScript and Rust)

- **History set.** Every path a commit of the line touched, per tip, in `.cache/f/history-paths.txt`; extended from the old tip, computed outside the publish round in chunks of 50 commits, with progress and cancellation. A running computation is finished although the tip moved and is then extended. The gate it feeds stops one thing: a replica with a lost register publishing a committed old version over the fleet's newer one.
- **Per-path answers** are kept per tip, so more than 64 candidates converge over rounds.
- **One round, one set.** While the publisher is still deciding on a path (history answer, unstable read, churn hold), the whole round waits, at most `heldSetMilliseconds` (120 s); then it leaves without it and the finding `partial-change-set` names the files, once per set of files. Sets of one round cannot be told apart, so changes of others in that round wait too.
- **A missing history set has no limit.** It is the publisher's own fault: changed files stay back until the set is there; `status` shows the error when the history cannot be read or is still missing after 120 s.
- **Start and resume.** The files without a row are listed, and noted as undecided, before a known file changes on other machines.

## Limits

- A writer that saves the importer in one round and creates the module in a later one is not covered; no import statement is guessed at.
- Commits that arrive faster than the set can be extended (2 s here) keep new files waiting until there is a pause.

## Measured (TypeScript twin, scratch clone of this repository, builds running)

First computation 41 s, after one new commit 2.2 s, stored 0.03 s; 771,482 paths, 25 MB. Rust not measured.

## Fault found before the install

The first build never took the computed set when it did not wait (the daemon's way) once a set for an older tip existed: every new file would have stayed pending, and changed files would have left without them after 120 s. No test had used "no wait" with a second tip. Fixed, with the engine test `a_publisher_that_never_waits_…` and a test through the daemon itself.

## Appendix: the files g1-server put back over g1-m03's versions

Ledger rows "temporary revert to base": 06:08:33 `🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🟦️.ts`, 06:09:21 `🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts`, 06:09:21 `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts`, 06:09:21 `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`, 06:09:21 `🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`

| put by g1-server | set | file | replaced g1-m03 put of | in the ledger | undone |
|---|---|---|---|---|---|
| 06:08:37 | 2 | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🟦️.ts` | 06:01:05 | 06:08:33 | no |
| 06:09:24 | 4 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts` | 06:00:30 | 06:09:21 | no |
| 06:09:24 | 4 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` | 06:00:32 | 06:09:21 | no |
| 06:09:24 | 4 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | 06:00:58 | 06:09:21 | no |
| 07:33:07 | 3 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🎛️controllers/🦀️.rs` | 06:00:28 | no | no |
| 07:33:07 | 3 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🦀️.rs` | 06:00:28 | no | no |
| 07:33:07 | 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs` | 05:52:20 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🦀️.rs` | 05:59:31 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs` | 05:59:44 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs` | 05:59:45 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/policy-sized.rs` | 05:59:47 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs` | 05:59:48 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` | 05:59:48 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs` | 05:59:48 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs` | 05:59:49 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs` | 05:59:51 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🍎️darwin/🦀️.rs` | 05:59:51 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs` | 06:00:28 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts` | 06:00:28 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🧬️schema/🔣️.json` | 06:00:30 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts` | 06:00:31 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🟦️.ts` | 06:00:32 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema/🔣️.json` | 06:00:35 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` | 06:00:39 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/reap-concurrency.rs` | 06:00:48 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🪦️warden-note/🦀️.rs` | 06:00:52 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/⏳️waits/🟦️.ts` | 06:00:55 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` | 06:00:57 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` | 06:01:02 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🦀️.rs` | 06:01:04 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🧬️schema/🔣️.json` | 06:01:05 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/capture-text.rs` | 06:01:05 | no | no |
| 07:33:13 | 30 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🎟️admitted/🧪️tests/🦀️.rs` | 06:01:06 | no | no |
| 07:35:15 | - | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` | 06:00:32 | no | no |

## New before changed: what a receiver sees (2026-12-22)

- **Batch.** In the daemon test the 20 changed files, the 20 new ones and one other file carry one change set (`1797944398389-000000-a`, size 41); a receiver holds a set until every member is there, then commits it.
- **Not enough.** Inside the commit the files are swapped one after another in hlc order; a set of more than 256 files is not marked at all, and a set older than 900 s is not gated (a receiver that was off). In all three the journal order is what counts, and the Rust publisher sorted by path: `app/` importers before `zlib/` modules. TypeScript already sends new files first.
- **Fix** (`ports/partial-batch/daemon-three-repairs.patch`): the Rust publisher sorts new paths first; the test asserts that no prefix of the journal holds an importer without its module, and that both are one set.

## The epoch test

Reproduced 4 times in 100 runs (4 in parallel, load about 30) and 0 times in 30 single runs: "local write raises the epoch of a". A file written before the first walk is published from the start-up discovery list, and that path does not raise the epoch. Fix in the same patch; to be confirmed with the same loop.
