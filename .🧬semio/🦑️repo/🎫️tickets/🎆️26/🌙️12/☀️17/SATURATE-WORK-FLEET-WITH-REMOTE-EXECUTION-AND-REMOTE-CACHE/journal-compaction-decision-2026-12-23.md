# Decision: compact the fleet journal? (2026-12-23, ~16:40, nothing changed)

**Recommendation: do not compact now.** Build the incremental history index (fix a). It removes the cost and keeps the history that compaction would delete.

## What exists

- **Nightly job** (`tech.semio.fleet.compact`, 03:30): `compact --collect-blobs`. It removes only the **hub's own** segments older than 14 days, never another origin's. Its blob collection has crashed every night in at least the last 8 runs: `ENOTDIR … v1/deletes/._g1-m07` (a macOS `._` file that the ledger scan treats as a folder).
- **Fleet compaction** (`repo replica compaction --plan|--apply`): snapshot, then remove segments of all origins below every holder's cursor and older than 3 h.
- `replica.compaction.automatic` is on, but the Rust daemon has no caller of `fleet_compact` (only the CLI verb). The last record is 9.8 days old.

## Why 258 MB

No cursor holds it back. Nothing runs that would remove it. A machine with sync off, silent over 12 h (m06, m12, m19) or never attested (m09) does not hold anything.

## What a run brings (`compaction --plan --no-blobs`, 19 s)

**169 segments, 230 of about 246 MiB.** Publish reads would drop from 265 MB to about 30 MB. If nearly all of the 250 s is that reading (inferred, not profiled), a turn drops to roughly 30–40 s.

## What is lost

The publish checks ask the journal whether local bytes are an **older fleet version** (`📮️publish/🦀️.rs` 449, 454, 509, burst 249). The snapshot holds only the newest version per path, so a removed version looks like new work.

| Stale files (differ from the hub, not edited) | m03 | m04 | m05 |
|---|---|---|---|
| total | 5913 | 8343 | 3413 |
| size matches **only a removable** version | 3584 | 5683 | 2460 |
| size matches a version that stays | 1168 | 1249 | 402 |

Compared by size, because the worker walk has no hashes, so these are upper estimates.

- First line of defence stays: a file that still equals the machine's register row is skipped, and a put carries its base. The loss matters for stale files that were touched or rewritten (a checkout, a lost register).
- The saved unpublished sets are not affected: none of their files equals an old journal version.
- **Journal gaps:** m19 (18 origins), m05, m06, m12 (4–5), m03 and m04 (2, among them the hub's segments from 1494 and 1495) would have cursors below the first kept segment. They then jump from the snapshot. That path exists in the engine, but I have not tested it with unpublished work present.

## Middle ways

| Option | Removes | Replay proof | Gaps for m03–m05 |
|---|---|---|---|
| Apply today's plan | 230 MiB | lost | yes |
| Hold for every cursor except m19 | about 227 MB | lost | no, only m19 |
| Only below every cursor, m19 included | 8.5 MB | almost whole | none |
| Archive the segments beside the store | as chosen | lost to the engine (it reads `segments/` only), but restorable | as chosen |
| Rewrite segments without `.git/objects` | about 40 % | kept | breaks all byte cursors: **no** |

If the speed is needed before fix (a) is rolled out: copy `origins/*/segments` to an archive, then apply while the m19 floor is the only one ignored. That needs a small change (holders are chosen by sync flag today), so it is not a plain command.

## Also seen

- The `._` crash is a one-line fix in the engine (skip entries that are not folders). Until then no blob is ever collected.
- m02 at 14:22–14:28: nothing found.
