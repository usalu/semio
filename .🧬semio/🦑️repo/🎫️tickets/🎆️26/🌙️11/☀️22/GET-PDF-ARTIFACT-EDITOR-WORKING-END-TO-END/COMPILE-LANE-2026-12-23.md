# 🧱️ Compile lane (2026-12-23)

`T` = this ticket folder. Logs: `T/🗑️generated/cargo/<name>.log`.

## Stage
- **`BUILD-HOLD` is up** since about 21:14. Rust changes of the `stdio` / `stdio-pdf` closure go in as patches until it is removed. The coordinator says when.
- `land22-describe` failed at 22:05 before compiling any component: the repo graph service's `nx` cache partition refused all operations ("Exact funded retirement evidence required"). A service restart clears it; the stop is refused while another agent's `activate-note-react-prototype` run (pid 47779) is attached.
- Nothing is served yet.

## Runs
| Name | Command | Result |
| --- | --- | --- |
| `land22-pdf` | `check --lib --keep-going --workspace` of the PDF workspace | exit 0, no errors |
| `land22-describe` | `sh describe-pdf-held.sh land22-describe --snapshot-root ~/.l/3f08/c/68730fa55cce` | exit 1, graph service partition failure, nothing compiled |

## Describe copy
The copy of the earlier describe was brought up to date with `sync-describe-copy.py` (260 files, from the list of `list-live-vs-copy.py`), so that only changed crates recompile. It includes the features lane's native-save page appending written at 21:13. It does not include later files of the signatures agent.

## Test groups
A, B, D, P, W: not run yet. They follow the launch.

## Graph service failure: cause and rerun

`land22-describe` failed because the retirement record `b/n-4e197a36….funded-retirement.json` carried the device number from before the 20:22 reboot (claim 16777232, live 16777234) and the cleanup refused it. The coordinator fixed the code; the fixed tool was promoted (`SEMIO_REPO_SEAL=promote`), the service stopped without kill, and the record was left alone.

| Run | Command | Result |
|---|---|---|
| `land22-describe-2` | `describe-pdf-held.sh land22-describe-2 --snapshot-root ~/.l/3f08/c/68730fa55cce` | exit 0, 2 components described, 2100 units compiled, 107 min 53 s; 8 live files changed during the run (first: note import `🦀️.rs`) |
| `land22-browser` | the same with `--facet browser` | running |

Free disk after the describe: 13 GB (`~/.l/3f08/x` 23 GB, build state `b` 41 GB).

## Served

**Address: http://127.0.0.1:57049/** (`launch-pdf-held.sh live`, kept running by the compile lane).

| Run | Result |
|---|---|
| `land22-browser` | exit 0, 2 components staged and described, 11 min 55 s; free disk afterwards 20 GB |
| `check-staged-components.ts` | `stdio` and `stdio-pdf` current (the signature files do not make them stale) |
| launch | `SERVED http://127.0.0.1:57049/` |
| `probe-served.ts` (`PDF_PANE_URL` set) | pane ready, one page canvas 928×754, page 1 shown, no console fault |

`probe-ui.ts` was not used: it now holds a drag journey, so the page check is `probe-served.ts`. `BUILD-HOLD` stays until the coordinator lands patches.

## Test groups on the steps 1-22 state

| Run | Result |
|---|---|
| `p-editor` | 166 passed, 1 failed: `editor::page_tests::content_operations::copied_text_keeps_the_visible_gaps` (`🧩️content-operations/🦀️.rs:400`); not analysed before batch 2 landed |
| `picker-jpeg6`, A, B, D, W | not run: stopped for batch 2 so old and new sources do not mix; to run after the batch 2 launch with `check-held.sh` |
| `feature-page-append` (features lane, reported by the coordinator) | 3 passed, 1 failed (flat delete) |
| `batch-check` (coordinator) | exit 0 on the build copy with batch 2 |

## Batch 2 describe and the full graph store

`batch2-describe` failed before compiling: graph store `b/g/m` over its 6144 MiB cap (6856 MiB). Two leaks in the repo tool, both fixed there (product fault, not a cache edit):

| Leak | Fix |
|---|---|
| `selected/*.partial.N.json` memo segments of plans that never complete | `retainPartialSegmentsV1`: per memo the newest 256, minus segments whose owners newer ones hold; runs at append, before seeding and in `repo cache gc` |
| superseded `inference/progress` sets | the existing `retireSupersededBuildGraphProgressV1` had no caller; `repo cache gc` now runs it |

Tests (all pass): admission-memo segments 6, `cache-gc/🪦️superseded-progress` 3, `cache-gc/🪦️publications` 3. Promoted, service stopped without force, `repo cache gc --area=graph,graph-inference`: 443 segments and 6 progress sets (1.48 GiB) removed; store 3815 MiB, 2.27 GiB free. `batch2-describe-2` started 05:08.
