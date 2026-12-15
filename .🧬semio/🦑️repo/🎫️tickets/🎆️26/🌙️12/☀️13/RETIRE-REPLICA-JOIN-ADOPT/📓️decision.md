# Retire `join --adopt`; every pre-existing tree joins receive-only

## Decision

`repo replica join --adopt` is **removed**, not rebuilt. A receive-only rebuild would do exactly what plain `join` already does on a fresh, divergent worktree (rebaseline marker `.cache/f/boot/rebaseline.json`): keep differing local bytes under `.cache/f/lost/`, install the fleet heads, publish nothing until caught up. Keeping a second verb for the same behaviour adds surface without adding safety.

Why adoption cannot be fixed cheaply:

- Its `published` step calls `publish_paths` / `publishPathsV1` for surveyed edits and new files with no compare-and-swap against the surveyed head, so a fleet edit between survey and publish is overwritten.
- Its survey and `plan_only` run on `Replica::open`, which seeds a snapshot only for compacted origins and folds one bounded `readEvents` batch: fleet files can be classified as new.

The engine's receive-only rebaseline has neither problem: the engine publishes only after it caught up with every origin and compared every head, and it publishes only paths the fleet never saw or edits written after the marker.

## Every path that ran an adoption, and what it does now

| Path | Before | Now |
|---|---|---|
| `replica join --adopt [--dry-run] [--force] [--sample]` (Rust + TS) | survey, classify, publish local work | flags removed; plain `join` joins a differing fresh tree receive-only |
| `replica relocate --phase move` (Rust + TS) | `adopt_in` / `adoptV1` in the new tree | the shared join core (`seed_join::join_in` / `joinV1`): receive-only when the new tree differs; step `adopted` renamed `joined`; `--dry-run`, `--force`, `--sample` removed |
| newer-code recovery (TS daemon, `newerCodeStepsV1`) | steps `dryRun` (adoption plan) and `adopt` | steps renamed `check` and `arm`; for the worktree recovery `arm` writes the rebaseline marker (`markRebaselineAtV1`), so the restarted daemon does not publish the code files that `apply` wrote over fleet heads; for the staged upgrade `check` is the self-check and `arm` the sealed-run request, as before |
| provisioning (`🐚️.sh`, `🔵️.ps1`) | `join --adopt`, `--plan` ran its dry run, `--force`/`-Force` | an existing checkout runs plain `join`; `--plan` says what the join would do; `--force`/`-Force` removed |

Removed with it: `🔁️replica/🧲️adopt/` (TS, schema, texts, tests, Python oracle, fixture), `🌱️replica-join-verbs/🧲️adopt/` (Rust), the classification table `classes` of the replica-verbs fixture and schema, the adoption texts. The relocation and access texts moved from the adoption catalogue to the replica catalogue.

## Behaviour notes

- The newer-code worktree recovery used to fail at `adopt` for any replica that had state (`already-joined`), so it never completed on a joined machine. Now it completes: files written before the marker that differ from the head are kept under `lost/` and set back to the head. Unpublished local edits made before the marker are therefore kept under `lost/` rather than published; nothing is deleted.
- A relocation into a tree whose shared files all match the store joins without a marker (nothing pre-existing to protect).
- The marker is stamped after the newest differing file (`atMs = max(now, floor(newest differing mtime) + 1)`, both twins), so a pre-existing differing file with a modification time in the future is never mistaken for an edit made after the marker and published.
- A worktree counts as fresh while it has no replica state (`state.ckp`, `state.wal`) before the replica opens, or while its replica holds no file and no queue. Before this, TS `joinV1` decided freshness from the opened tables. A relocation writes `machine.json` into the new tree (`carry`), so the replica opened through the "state missing" path, `rebuildFromStore` queued the whole manifest and the survey was skipped: a stale differing file stayed in place unmarked, and the next daemon run would have published it. The relocate test caught this (a stale `b.txt` dated 30 days ahead).
- The join drains its queue: it applies again while a pass makes progress and waits up to 4 × 500 ms when a pass applied nothing while entries stay queued (a ref whose objects are not there yet, a file inside the racy window); what is still queued afterwards is left to the daemon. Rust (`follow_once` loop) and TS (`applyQueue` loop) are kept in step.

## Verification

- `repo cargo test -p semio-framework-repo-cli-replica-verbs-conformance --lib`: 10/10, including the receive-only join with a future-dated file, the refused adoption options and the receive-only relocation.
- `repo cargo check -p semio-framework-repo-cli-command-tree --tests` and the join/conflict/replica-verbs crates: clean.
- `repo typecheck` on every changed TS file: 0 errors.
- `repo test-file`: relocate 8/8, newer-code 13/13, snapshot-upgrade 6/6, replica-verbs 35/35, topology 79/79 (`🔵️.ts` skips on macOS), replica suite 90/90 in one run.
- The replica suite test "a retired daemon reports one retired event, publishes nothing …" failed in 2 of 3 runs, once before any of the join freshness/loop changes. It joins into an empty tree, so the join path is unchanged for it: a pre-existing flake in the retired-daemon publish gate, left as a follow-up.

## Follow-ups

- The CAS disk guard of `repo test-rust` refuses with `process.disk.low-space` (106 %) while `df` shows 21 % used; `repo cargo` was used instead.
- Flaky retired-daemon test above.
- `openReplicaV1` on a tree with `machine.json` but no state rebuilds from the store by queueing every manifest entry; outside `joinV1` (which now surveys first) that path assumes the tree matches the store. Worth a look for corrupt-state recovery on a tree with local edits.
- Plain join no longer normalises non-NFC names the way adoption did; such names stay refused by the path policy.
