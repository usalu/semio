# 📤️ Created files that never left their machine

Stage: `stage/` in this ticket. Nothing is applied to the live tree, no replica was touched, no Cargo command was run.

## Diagnosis against the current source
The diagnosis (`GIS-PLUGIN-END-TO-END/replica-created-files.md`) describes the running binary `fb1d489b` (sources `e13d499a`). The live source is newer:
- A: `SealRecheck` already looks for the own seal every 60 s, so a closed ground opens without a restart.
- B: `committed_paths` asks only about the new paths and steps back up to 16 commits when the tip is unreadable, so genuinely new files already publish over an incomplete history.
- `replica-unreadable-history-draft.patch` no longer fits (new signature, rewritten branch) and is not used.

## What was still open, and what the stage changes
| Cause | Gap | Change |
| --- | --- | --- |
| A | Paths touched while the ground was closed left the queue and waited for a later sweep or walk (Rust only; the TypeScript twin kept them) | They stay queued, are paced by `heldPublishMilliseconds` (10 s) and are flushed as soon as the seal is found |
| A | A seal or directory that could not be read counted as "not sealed" | The look returns an error; the notice `daemon.seal-unreadable` (EN, DE) states it; the recheck goes on |
| A | Every look searched all snapshots and read each seal twice | The snapshot of the embedded source digest is asked first, and the search stops at the first match |
| B | Git was asked again on every pass, silently | Pauses of 10 s, doubling to at most 10 min, per path (`⏳️history-retry`) |
| B | No finding | From the third failure on, one `history-unreadable` finding (EN, DE) with the number of paths, the first path and its attempts; it ends when no path is stuck |
| B | An unknown finding costs the machine its trust in the manifest | `history-unreadable` is a neutral kind in `🔏️trust` (Rust, TypeScript, Python oracle, one vector) |

The rate is bounded, not the number of attempts: a path is never given up, because that would lose the file again. A committed, unchanged file whose newest tree is missing is still held; existing tests demand that.

The retry policy is schema-first (`🎣️tiers/⏳️history-retry/🧬️schema/🔣️.json`), with vectors for Rust and TypeScript and a SQLite oracle. The seal look has vectors and a SQLite oracle too. `🔏️held-ground.json` is played by Rust only.

## Verified (`repo stage test`, 2026-12-22)
| Test file | Result |
| --- | --- |
| `🎣️tiers/⏳️history-retry/🧪️tests/🟦️.test.ts` | 5 pass |
| `🔁️replica/🏃️daemon/🧪️tests/seal-recheck.test.ts` | 2 pass |
| `🔁️replica/🏃️daemon/🧪️tests/seal-look.test.ts` (vectors against SQLite; the implementation is Rust) | 8 pass |
| `🔏️trust/🧪️tests/🟦️.ts` | 8 pass |
| `🔁️replica/🧪️tests/🧬️replay-history.ts` | 23 pass, **1 fail** |
| `🆕️created-first`, `👀️unpublished`, `🕳️blind-puts`, `🚪️publish-gate` in `🔁️replica/🧪️tests` | 12 pass |

Before the implementation the two `history retry:` tests failed; now they pass. The Python oracle of `🔏️trust` exits 0. The rest of the replica tests was not run.

### Two live defects the gates will meet, not caused by the stage
- `replay-history.ts`, "deleted with a tombstone in the journal is published again while the history is complete", also failed in the run with the unmodified live `🔁️replica/🟦️.ts`. Cause not investigated.
- `repo stage typecheck` reports one error, at `🔁️replica/🟦️.ts:2924` (live line 2891), a line the stage does not change: `editedAfterRebaselineV1` in `🛬️materialise/🟦️.ts:140` takes a fifth argument `published` and this caller passes four. No type error comes from the stage. It may be related to the failing test; that is a guess.

## Not verified
- **All Rust is uncompiled.** `rustc -Z parse-crate-root-only` accepts the syntax of every staged Rust file; names, types, borrows and tests are unchecked.
- `rustfmt` is not installed for the toolchain; the formatting is by hand.
- `repo land check` was not run: its gates include a Rust check.
- Nothing was tried on a real daemon or a second machine.

## Cargo commands to run
Run them one at a time from the repository root, with `STAGE` set to the absolute path of `stage/`:

```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-tiers history_retry
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-supervisor
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-native
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-engine
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-daemon
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-replica-journal
```
```bash
repo stage cargo "$STAGE" --store=shared --configuration=prototype -- test -p semio-framework-trust
```
New Rust tests: `the_history_retry_follows_the_shared_vectors` (tiers), `the_seal_look_follows_the_shared_vectors_and_never_takes_an_unreadable_seal_for_an_answer` (native), `an_unreadable_history_is_asked_with_growing_pauses_reported_and_published_once_it_answers` and `what_changes_while_the_ground_is_closed_waits_and_is_published_once_it_opens` (engine). The engine tests also compile `semio-framework-replica-engine-refresh`, which holds the publisher.

## Landing
1. The commands above pass, and the two live defects above are repaired or recorded as live reds; otherwise the gates may refuse the stage.
2. `SEMIO_LANGUAGE=en repo land check "$STAGE"` (starts Cargo).
3. `SEMIO_LANGUAGE=en repo land "$STAGE" --title "Replica publishes created files"`; add `--rebase` if a staged file moved. At the time of writing no base had moved.
4. The running daemons change only with a promoted native: `repo run repo-mcp:install` on the publishing machine, trial, promotion, then the handover (each daemon looks every 5 min). The binary in use lacks even the recheck, so **one handover or restart per machine is still needed**.
5. Before the restart of this Mac, copy changed files aside: the diagnosis counts 105 paths with another fleet head that may be moved to `.cache/f/lost`.
6. Afterwards expect `publishGround: "ok"` in `attest.json`, and look at `repo replica status` for held paths.

`write-stage.py`, `edit-typescript.py`, `edit-rust.py` and `edit-trust.py` record how the stage was made. They are not to be run again on it.

## Follow-ups, not done
- Find out why a ref reached a machine without its tree; that is what makes a history unreadable.
- Snapshot directories under `bootstrap/code` without a seal are never pruned.
- `🔁️replica/⚙️engine/🚧️faults` is an unreferenced copy of `📒️journal/🚧️faults`.
- Held files are hashed again on every pass.
