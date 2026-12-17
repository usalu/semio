# 🪙️ Scalable Micro-Commit for Huge Checkpoint Diffs

## Measured on the shared worktree (2026-12-15, 7 241 staged paths, 357 625 tracked files)

| Step | Before | Cause |
| --- | --- | --- |
| `repo micro-commit diff` | 27 s, **1.23 GB / 33.5 M lines** on stdout | dumped `git diff --cached` whole; buffered three times (`Said.out` trim, `format!`, write) |
| agent reading that output | hours, mostly skipped | no agent can read 1.2 GB; the skill told it to read the full patch |
| `prepare` without bullets | same 1.2 GB dump on stderr | printed staged path list + full patch |
| metrics scan | minutes per prepare (cold every time) | cache keyed by HEAD → invalid after every commit; scanned the **worktree** (not the index) and parsed ~2 GB of JSON every run |
| numstat for deltas | ~9 s, twice | `accumulate_staged_uloc` and `accumulate_staged_size` each ran `git diff --cached --numstat` |
| bullet coverage check | O(staged²) | `matched.contains(path)` on a `Vec`; tokens recomputed per path |

## Design

- **`diff` is a bounded digest** (`📝️commit/🗜️digest`): tally, areas the bullets must cover, auto ticket bullets, a weighted folder tree (≤ `--rows`, default 80; heaviest folders open first) and excerpts (≤ `--bytes`, default 48 000) ranked plans → ticket notes → guides/features → schemas → focused edits (≤ 400 changed lines), one per class and folder group. One `git diff --cached --no-renames --raw --numstat -z` call feeds it; excerpts are fetched per picked path only.
- **Drill-down** stays bounded: `diff -- <path>…` scopes the digest; `diff --patch -- <path>…` prints the raw patch and refuses without paths.
- **`prepare` without bullets** prints the digest instead of the patch.
- **`metrics`** subcommand prints the footer alone (preview, timing).
- **Blob-keyed metrics** (`📊️metrics/💾️scan`): the tree to count is explicit (`Tree::Index` for micro-commits, `Tree::Revision(head)` for bundle commits). Every `(blob id, unit)` is counted once and cached in `.git/compose-metrics-blobs`; misses are read with `git cat-file --batch` in ≤16 MB batches across up to 8 workers, with progress and cancellation. The cache is pruned to the scanned tree. The old HEAD-keyed JSON cache and its plausibility heuristics are gone.
- **One numstat** for staged uloc and size deltas (`accumulate_staged`).
- **Linear coverage check** (`partition` with a matched bitmap, deduplicated tokens) shared by `uncovered_staged_areas` and the new `staged_area_counts`.

## Tests

- Language-agnostic corpus `🗜️digest/🧪️tests/🔣️.json` (+ schema), replayed by Rust (`corpus::digest`), the TypeScript mirror (`🗜️digest/🟦️.ts`, Bun) and an independent Python model (`🐍️.py`); includes a code-point vs UTF-16 ordering row.
- `🧪️tests/🔬️micro-commit-metrics-cache` feature + fixture: warm cache equals cold scan of the **index** (unstaged edits ignored); byte totals cross-checked with `git cat-file -s`.
- `repository::micro_commit_diff_prints_a_bounded_digest`: 301 staged files, row limit, scoping, `--patch` refusal and raw output, `metrics`, `prepare` digest.
- Fixed the staged-index test reading its fixture from a wrong folder, and the commit text catalog test that only scanned `.ts` sources for key usage.

## Follow-up

- `repo commit diff` (bundle commit) still prints the full `lastWIP..HEAD` patch; it should reuse the digest over a revision range.
