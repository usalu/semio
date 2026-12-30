# ⏸️ The healer pauses a disk collection that frees nothing

Stage: `~/.local/share/semio/healer-collect-pause-stage` (not landed; for the window at 06:30 on 29 December). 8 files, all with `bases` = live at 22:53 on 28 December, `deletes: []`.

## Rule (policy `actions.collect-disk` of `🚑️healer/🧬️schema/🔣️.json`)
- `emptyBelowBytes` 1 GiB, `emptyPauseMaximumMilliseconds` 8 h, `emptyWakeBytes` 2 GiB, `auditRows` 4000.
- Wait from the start of the last collection to the next: 1, 2, 4, 8 h for 1, 2, 3, 4+ empty answers in a row.
- Empty answer: `failed`, not timed out or cancelled, freed bytes known and below 1 GiB.
- Waking ends the pause back to the usual 1 h cool-down (not to zero: a peer whose disk filled is collected once 1 h has passed since the last start). A collection that then finds 2 GiB less free than the one before left starts a new row at 1.
- One `held` row per pause (`heal.collect-paused`, en and de), written by the healer that ran the empty collection, from the second empty answer on. None per round. A later, longer pause gets its own row.
- State: only the shared audit. A failed row carries `detail.emptyInRow` and `detail.collect.freeAfterBytes`; `healHistoryV1` reads the newest ended collection per peer. Audit rows written before the landing count as 0, so every row starts at the first collection after it.

## Found while building
- The most common empty answer ("freed nothing") did not reach the audit as data: the gate answers it with status 1 and `ok:false`, so the healer kept only the text and dropped the result. The stage keeps the result (`detail.collect`); without this the rule would never apply to those peers.
- 400 audit rows per healer are about 13 h at the present rate (assumed from 48 h averages), too close to an 8 h pause; `collect-disk` rows are now read from the newest 4000 lines.

## Which healer runs
- Measured on g1-server: the `fleet-mesh` process is `bun …/🚑️healer/🟨️.mjs sidecar` from the worktree (`SEMIO_FLEET_BOOT_SOURCE=worktree`).
- g1-m07 reports a running `fleet-mesh` sidecar; the topology declares the same `.mjs` for it. That other workers run it is assumed from the topology, not measured, although their daemons attest native code.
- The Rust twin (`🦀️.rs`) has no caller outside its own tests (grep of `healer::` and `::plan(`); it matters only with a new binary. None built, published, approved or sealed.
- When the running healers pick up the new text after landing was not checked.

## Evidence
| What | Result |
|---|---|
| Fixture plan cases against the live rules (`healer-collect-pause-red.sh`) | red, 4 of 49 |
| Old Python oracle against the new fixture | exit 1, the same 4 |
| The two new behaviour tests against the live `🟨️.mjs` (two stub exports added, scratch mirror) | red, 2 of 2 |
| New Python oracle against the new fixture and schema | exit 0 |
| Six rule tests of the stage in a scratch mirror, `bun test -t`, outside `repo stage test` | 6 pass, 0 fail, 26 filtered out |
| `git merge-file -p` with `healer-check-before-replace-stage`, `🟨️.mjs` and schema | exit 0 both, merged syntax and JSON valid |
| The same with `mesh-41-joined-stage`, `mesh-41-CHECK-ONLY-stage`, `mesh-read-parts-stage`, `mesh-test-guard-stage` | exit 0 |
| `landing-renews-tools.py` | renews nothing (8 files, 0 in the tools), exit 0 |

The merged result with the other stages was not tested, only merged.

## Queued, not yet run (hub-slot, session `worker-readiness`, place about 33 at 22:53)
- `healer-collect-pause-tests.sh` (7 healer test files), log `🗑️generated/healer-collect-pause-tests.log`, last line `healer-collect-pause tests exit N`.
- `healer-collect-pause-types.sh`, log `🗑️generated/healer-collect-pause-types.log`.
- `healer-collect-pause-cargo.sh` (`cargo check --tests` of `semio-framework-replica-sidecars`; no Rust test runs), log `🗑️generated/healer-collect-pause-cargo.log`.

Land only after all three end with exit 0.

## Files
Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/`: `🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`, `🦀️.rs`, `🧪️tests/🟦️.ts`, `🧪️tests/🦀️.rs`, `🧪️tests/🐍️oracle/🐍️.py`, `🧪️tests/🧫️fixtures/🔣️.json`.
Ticket scripts: `healer-collect-pause-{stage,fixture,code}.py`, `healer-collect-pause-{red,tests,types,cargo}.sh`.
