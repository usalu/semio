# Replica daemon memory (g1-m20, 2026-12-23)

Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`.
Nothing in that folder was changed, built, installed or restarted.

## Result

- Baseline: the daemon holds one row per path it has ever seen, deleted ones included. 54% of all rows are deleted git objects.
- The rows are held as two String-keyed maps: `⚙️engine/🦀️.rs:53` `files`, `:54` `manifest`. No file contents are held; blobs are stored from the file (`store_blob`).
- Every save copies all rows again: `⚙️engine/💽️persist/🦀️.rs:21` (`snapshot`), then tables and part bytes in `💽️engine-persist/🦀️.rs:101-120` (`write`). Saves are at least 60 s apart.
- A publish call that needs history indexes every journal event of every origin (`📜️engine-history/🦀️.rs:57`, 262 MB of segments on the store) and frees it with the round.
- Unbounded growth is not shown. The footprint swings; the row count grows slowly and never shrinks.

## Measured

Checkpoint (`state.ckp`, 270 MB; counted with `offload-saturation-replica-state.py`):

| rows | count |
| --- | --- |
| all | 1,320,990 |
| put | 414,765 |
| link | 108,041 |
| delete | 797,438 |
| delete below `.git/objects` | 715,512 |
| delete below tickets / `.cache/f/index` / `.bazel-sandbox-*` | 43,780 / 11,282 / 15,164 |

Path bytes alone: 134 MB, held in each of `files` and `manifest`, and again in every save copy.

Footprint (`footprint`, no elevation):

| process | age | footprint |
| --- | --- | --- |
| pid 58087 | about 2-8 min | Malloc Small + Large between 1.7 and 2.8 GB, up and down within 30 s |
| pid 75947 | about 1 min | 871-964 MB, peak 1585 MB |

The daemon ended with 130 and was started again at 13:41Z (`fleet/entry/notes.txt`), during the measurement.

Other machines (blocker g1-server-1338, measured by another agent): 1.8-2.9 GB at 0.5 h, 2.0-3.6 GB at 8-37 h, swinging by about 1.5 GB; about 1.4 KB and 9 allocations per row.

## Why the two numbers

- 1.9 GB after two minutes: load reads the 270 MB checkpoint, builds columnar tables, then `files` and `manifest` with 1.32 million entries each; the first save and publish come on top. Read from code, not measured per structure.
- "Keeps growing" (2.3, 3.5, 2.9 GB): single samples of a value that swings by about 1 GB (save copy, journal index, walk list). macOS malloc keeps freed regions (152 MB reclaimable in one sample; g1-m22-123 reports empty large regions). The permanent part is new rows: 4 new paths in 40 s here; 27,000 more than g1-server had 10 h earlier (another machine, so only a hint).
- Not excluded: a slow leak or fragmentation over hours.

## Why no code was written

- Open blockers g1-server-1301 and g1-server-1296 ask everybody not to edit the replica engine, daemon, publish or their tests until the g1-server landing planned for 12-23. No `repo claim` shows this; the blockers do.
- No builds are allowed, so an engine change could not be compiled, and the tree replicates to all machines at once.
- Hint left as a confirmation on g1-server-1338 (accepted, p1).

## Proposed fix, in order

1. Drop delete rows below `.git/objects/` from `files` and `manifest` when both hold the same delete and the path is not queued, at state load and after apply (Rust and TS twin). Removes up to 715,512 of 1,320,990 rows (54%). Saving in bytes not measured; blocker estimate up to about 1 GB.
   - Fits existing rules: `proof_row` already leaves `.git/objects` out of the digest (`🧾️manifest-proof/🧮️digest/🦀️.rs:35-36`).
   - To check first: `⚙️engine/🌿️stage/🦀️.rs:148` writes such delete rows; verdicts that read a tombstone (`stale_over_delete`, loose drain, rejudge, jump to a store snapshot). A replayed old put would bring an object file back, which the loose drain then removes again.
2. Save without the extra copies: let `write` consume the row vectors, or keep the columnar tables as the live state instead of the two maps (the compact index).
3. Index only the journal events of the admitted paths per publish pass, or keep one compact index.
4. A footprint budget with a handover restart as a guard, not as the fix.

## Test material (ticket folder, not yet in the tree)

- `replica-memory-rows-fixture.json`: drop cases and an object churn (200 rounds of 50 objects).
- `replica-memory-rows-oracle.py`: reference answer; run with `python3 -I`, result `ok 10003 -> 3`.
- No Rust or TS test runs against the engine yet.

## Measurement that settles the swings

Sample `footprint` every 5 s for one hour next to `.cache/f/health.json` (`sweep.phase`), `.cache/f/boot/beat.json` (`step`) and the modification time of `state.ckp`. A leak shows as a rising minimum. Per-structure bytes need an allocation counter logged by a newly built daemon.

## Installing a fix

- The running daemon is `~/Library/Application Support/semio/fleet/entry/native/repo` (15:55 on 12-22). A locally built binary is unsealed and runs receive-only: it publishes nothing (see `replica-stuck-incoming.md`).
- A publishing fix needs a sealed release from g1-server that every machine adopts, then a daemon handover.
- The fix changes local state only, not the protocol, so machines can update one after another; each saves memory only once updated.
