# Why one `repo land` takes ~70 min on the hub, and the staged fix (2026-12-24)

Stage (not landed): `~/.local/share/semio/landing-speed-stage`. Host during all measurements: 10 cores, load average 80–110.

## Measured costs

| Run | Total | Scratch overlay | Type check gate | of it waiting for a memory grant |
|---|---|---|---|---|
| `…151908397Z-62411` first landing | 4167 s | 1324 s (full walk) | 1031 s | no waiting lines |
| `…151843555Z-61748` stage test | 1355 s | 1113 s (full walk) | – | – |
| `…163037863Z-72053` batch | still running when measured | 745 s (**journal refresh**, 340 changes, not a full walk) | 2616 s | 1831 s (1660 + 5 + 166), so ≤ 785 s compiling |

### Where the 745 s of the journal refresh went
Reconstructed from the birth and modification times of the entries of `~/.l/3f08/warm-0` (start = mtime of `warm-0.lock` 17:32:47, end = `warm-0.sync.json` 17:45:12).

| Interval | Seconds | Step |
|---|---|---|
| 17:32:47–17:34:15 | 88 | journal refresh of `🧰️framework`, `🌎️hub`, `.storybook` (listing of the live folders for the unreported paths, 150 `node_modules` re-synced) |
| 17:34:15–17:34:20 | 5 | root files, root `node_modules` |
| 17:34:20–17:35:01 | 41 | `.cache` mirror, `.nx` |
| 17:35:01–17:42:39 | **458** | `✏️s`: full compare walk on **every** warm run, journal or not (`landLinkWorkspaceV1` → `landLinkRustRootV1` → `landUpdateTreeV1`; 133 643 tracked files, 114 058 folders) |
| 17:42:39–17:42:55 | 16 | manifest folders, inputs |
| 17:42:55–17:45:12 | **137** | nested dependencies and relink walk over the **whole** overlay (≥ 160 000 folders, `readdir` + 2 `lstat` each) |

The warm cleanup also removes and recreates every entry outside the cloned roots each run (the 5 + 41 + 16 s).

## Cause
- `landUpdateTreeV1` compared one entry at a time with synchronous calls, and asked each folder for its status about five times. The walk waits for metadata, so one call in flight leaves the disk idle.
- The relink visited every folder although it can only act on the root, folders with a `package.json` and folders with a `node_modules` entry.
- Type check: the first run compiled ~1000 s under load (candidate 4 GB, then baseline 2 GB). The batch spent 70 % of the gate in the hub-wide memory queue ("admitted ahead", "behind cargo/projects"); that is admission on a saturated host, the same queue its test files waited in (up to 571 s in the first landing).
- Side finding: `finish` renewed the record's `at` on every journal refresh, so "the last full walk is older than the declared age" (6 h) only fired after 6 h without any landing. A journal miss could persist for as long as landings kept coming.

## Which cost the stage fixes
The overlay. By wall clock the batch's type check gate (2616 s) was larger than its overlay (745 s), but 1831 s of it was queueing for memory, which is not the gate's work. Compile (≤ 785–1031 s) is smaller than the overlay (745–1324 s). The queue wait is **not addressed** here.

## What the stage changes (`🚉️land/🪟️overlay/`)
- New `🚶️walk/🟦️.ts`: bounded concurrent walk (`landWalkV1`), folder sync (`landSyncFoldersV1`), relink candidates (`landRelinkFoldersV1`).
- `landUpdateTreeV1` uses it (width 32, `🧬️schema` `Walk`). Same comparison as before (size, mtime, link target, removals) for every entry: **no journal trust added**, so every change the old walk found is still found, including those the journal misses. Folder types come from the listing. This covers the full walk, the `✏️s` walk and stage runs (which use the same function).
- `landLinkWorkspaceV1` relinks only the candidate folders (equivalent: the relink does nothing elsewhere).
- `🔄️refresh`: a journal refresh keeps `at` of the last full walk. This makes `🧰️framework`/`🌎️hub` really walk every 6 h again, so about one landing per 6 h pays a full walk.

## Before/after on real samples (read-only source, `✏️s/🔌️plugins/🏗️fem`, 4849 folders, hub load ~100)
| | before | after |
|---|---|---|
| folder sync | 15.1, 17.1, 19.8, 21.9 s | 2.3, 3.0, 5.1 s (width 32) |
| relink | 8.3, 9.8, 13.0 s | 1.2, 1.8, 2.3 s (incl. candidate listing) |

Projection, **not measured end to end**: with 3–6× on the 458 s and 137 s parts, the 745 s journal refresh would be about 250–350 s. Full walks should shrink similarly.

## Tests
Run with `bun test` directly in a scratch mirror (live tree symlinked, land files and staged files copied), not through `repo`:
- new `🚶️walk/🧪️tests` (JSON cases, Python `os.walk` oracle): 19 pass
- `🔄️refresh/🧪️tests` incl. new age case (`🔣️age-cases.json`, `🐍️age-model.py`): 5 pass
- `🪟️overlay/🧪️tests` 3 pass, `🧷️stamp` 3 pass, `♻️overlay-update` 6 pass
- `🚉️land/🧪️tests/🟦️.ts` filtered to overlay/link/dependency names: 28 pass, 54 filtered out (**not run**)
- `🪟️cache-alias`: 4 fail, identically on the live tree without the stage (existing red)

**Not run:** `repo stage test` (the batch was still running), type check, an end-to-end overlay build with the stage, Windows and Linux.

## Open
- Run `repo stage test ~/.local/share/semio/landing-speed-stage --language=en -- <test files>` after the batch.
- Memory queue: the type check gate queues from the moment it asks; the test gate keeps one queue position for all its files. Giving the landing's compiler runs the landing's start as queue position is a candidate, to be measured first.
- `🎭️stage-run/🟦️.ts` also writes `at:now()`; whether journal runs there postpone the aged walk the same way was not checked.
- The `✏️s` walk could be driven by the journal like the other roots; not done, because it would drop the per-run full compare.
- The 88 s listing of unreported paths is still sequential (`landExcludedPathsV1`).
