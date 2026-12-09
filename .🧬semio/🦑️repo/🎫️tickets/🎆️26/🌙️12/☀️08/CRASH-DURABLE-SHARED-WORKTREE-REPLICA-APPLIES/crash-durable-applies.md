# ⚓️ Crash-Durable Replica Applies

Follow-up of ticket 26/12/07/HARDEN-WINDOWS-WORKERS-AGAINST-REDIRECTOR-BUGCHECKS. On 2026-12-08 a 0x0A bugcheck on g1-m05 left 35 files that the replica had just applied as NUL bytes at their full size. The state recorded them as applied, with that size and modification time, so no rescan noticed them, and any later edit check would have published the NULs to the whole fleet.

## Defect

- `materialise` (TypeScript) and `⚙️engine/🛬️follow` (Rust) copied each blob into `.cache/f/tmp` and renamed it over the target without fsync ("the tree is a cache and a rescan restores the state").
- The state rows (WAL frame or checkpoint) were fsynced. A row could therefore become durable before the bytes and the rename it names.
- After a crash, this leaves either a torn file (all NUL, same size and time) or a reverted rename (old content while the state says new). The power-loss test reproduced both.

## Choice by measurement

Script: `fsync-bench.ts` in this folder. Run on g1-m05 (Windows 11, NVMe, under build load, CPU 22 %), 2,000 files of 1.5 KB, three runs:

| Variant | ms per file |
|---|---|
| copy + rename, no fsync (before) | 1.22 – 1.39 |
| fsync before rename | 1.62 – 1.93 |
| fsync before rename + barrier for the batch | 1.79 – 2.13 (barrier 41 – 53 ms per 2,000 files) |
| fsync in 8 / 32 parallel lanes | 2.97 – 5.42 / 4.39 – 6.29 (slower on Windows) |
| rehash after an unclean shutdown | 0.12 – 0.14 (paid only after a crash) |

With 300 files of 64 KB: 1.45 ms per file plain, 2.24 ms with fsync and barrier.

**Picked: fsync the staged bytes before the rename, plus a durability barrier before every state persist.** It costs about 0.4 to 0.7 ms per small file. The rehash alternative is cheaper but was rejected:

- it depends on detecting the unclean shutdown (stale lock or boot id);
- it must track which paths were applied since the last clean persist, across checkpoints;
- in the meantime it still leaves names that point at lost bytes, and reverted renames that a rescan publishes as local edits.

## Implementation

| Where | What |
|---|---|
| `🔁️replica/⚓️durable/` (new) | `🧬️schema/🔣️.json` (Policy, Verdict, Case, Finding, Fixture), `📖️texts/🔣️.json` (en, de), `🟦️.ts`: `tornVerdictV1`, `zeroFileV1`, `createDurabilityV1` (barrier), `createTornLedgerV1`, `tornFindingV1`. `🦀️.rs` is the Rust twin and is part of the engine crate (`#[path]`). |
| Barrier | `note(directory)` after every rename, link or unlink of an apply. `settle()` runs before the WAL append and before every checkpoint (TS), and before `save_state` (Rust). On POSIX it fsyncs each noted directory, or the nearest existing ancestor of one that is gone. On Windows it replaces `.cache/f/durable` and fsyncs it: the flush of the NTFS log covers every earlier rename and unlink (reasoned, not yet confirmed by a Windows crash). |
| `🛬️materialise/🟦️.ts` | `copyVerifiedV1(..., {sync:true})`, `installMerged` fsyncs, notes for put, link, delete, respell and merge. New `restoreTornV1` re-applies from the store: verified, fsynced, renamed and noted. It says `torn-restored` and counts the restore for the finding. A missing blob is wanted and the path is never published. New `durabilityOf`, `tornFindingsV1`. |
| `🔁️replica/🟦️.ts` | The barrier is in `appendLog` and `checkpointReplicaV1`. In the publish step (`prepare`), a same-size file whose hash differs is checked with `tornVerdictV1`; on `restore` it is restored and not published. The health record also carries the torn finding. Event `torn-restored`, drift kind `torn`. |
| `🧮️operations/🟦️.ts` | `verify` reports a NUL file at the store size as `torn` instead of `content`. |
| Rust engine and daemon | `follow` copies with `Sync::Yes` and notes for put, link, delete and merge; the merge file is fsynced. `restore_torn` is added. `publish_paths` restores instead of publishing (`Report.restored`). `save_state` settles the barrier first. The daemon's health findings include the torn finding. The `decide` closure no longer borrows `self`. |
| `🧬️schema/🔣️.json` (replica) | EventName gains `torn-restored`, plus `conflict`, which was emitted but missing from the schema. Drift kind gains `torn`. |
| `🧪️tests/🐍️.py` (replica) | `compare` reports `torn` like `verify` does. |
| README | "Writes": durability order, the measurement, the rejected alternative, the power-loss test and the torn guard. "Verify": run it after every unexpected reboot; the `torn` kind; `touch` restores a torn file. A Parts row for `⚓️durable`. |

## Tests

- `⚓️durable/🧪️tests/🔣️.json`: 13 language-agnostic verdict cases, all built from bytes (`zero` + `text`), including a case of 3 MiB plus one byte, and 2 finding cases (en, de).
- `⚓️durable/🧪️tests/🐍️.py`: an independent standard-library oracle with its own sha256 and NUL test. It renders the findings from the catalogue.
- `⚓️durable/🧪️tests/🟦️.ts`: 8 pass. Schema closure, the verdicts from the bytes on disk, the findings, agreement with the Python oracle, the NUL test edge cases, the ledger window, the POSIX and Windows barriers, cancellation.
- `⚓️durable/🧪️tests/🦀️.rs` (Rust): 3 pass. The same fixture, the findings, the ledger and the barrier.
- `⚓️durable/🧪️tests/🔌️power-loss.ts` is the crash simulation, 4 pass. A mocked `node:fs/promises` keeps a page cache:
  - a written file that was not fsynced is dirty; at the cut it becomes NUL bytes of its size and keeps its time, as on g1-m05;
  - a rename or unlink that no barrier covered is undone.

  The test cuts the power after each of the 17 mutations of a follow-and-close round, restarts `b`, settles both machines and requires both trees to equal the expected tree and `verify` clean. The same sweep with the fsync of the bytes ignored, or with the barrier ignored, fails, so each half is needed. Before the fix the sweep failed at mutation 11: a reverted rename was never repaired. A fourth test turns an applied file into NUL bytes with a new time: `verify` says `torn`, the publish restores it (`torn-restored` and a bilingual finding), and nothing reaches the other machine.
- Existing suites:
  - `💥️killpoints.ts`: 4 pass. Its `shared()` helper compared `\` paths on Windows, so it failed at the first trial and the sweeps never ran there. Fixed with `split(sep).join("/")`.
  - Replica `🧪️tests/🟦️.ts`: 74 pass, 4 fail, 1 error. All are in code this ticket does not touch:
    - the relay renames under Windows sharing (EPERM, 2 tests);
    - a test filename with `:`;
    - `lostFiles` compared with `/` against `\` paths.
  - `apply-guard`, `heal`, `tend-blobs`, `large-publish-retry`, `vanished`, `local-only`, `scratch-full`, `staged-put`, `merge`, `delete-breaker`: pass.
  - `trust` (a filename with `*`) and `delete-breaker/🔗️replica` (Windows has no exec bit) each fail one test on Windows. Both are unrelated.
  - Rust engine: 12 pass, 2 fail. Rust daemon: 5 pass, 5 fail (timeouts). The same tests fail identically on a baseline build with this ticket's edits reverted (`baseline-engine.py`, `baseline-daemon.py`), so they predate it. The engine's own test used `semio_framework_replica_engine::` inside the crate and did not compile; it now uses `crate::`.
- The self-check (`selfCheckV1` over `🤝️shared-worktree`) is ok: 69 modules, 43 schemas and 12 catalogues load.
- `tsc` over the touched files reports 19 errors, all in `📚️library/🏗️build` and caching modules, none in shared-worktree.

## Not done here (follow-ups)

- No real kernel crash was run, so the NTFS log-flush argument for the sentinel stays reasoned.
- A torn file whose size and time still match the state is not found by any tier, only by `verify`. Checking every path applied since the last clean persist after an unclean shutdown would close that gap; the fsync makes such files impossible for this code's own applies.
- `replica verify` stops at g1-m02 segment 92 ("Closed fleet event required") on this machine's installed code. This was not examined here.
- Pre-existing Windows test failures: the relay EPERM, the `:` and `*` filenames, the `lostFiles` separators, the exec bit, the engine symlink scenario and kill test, and the daemon integration timeouts.
