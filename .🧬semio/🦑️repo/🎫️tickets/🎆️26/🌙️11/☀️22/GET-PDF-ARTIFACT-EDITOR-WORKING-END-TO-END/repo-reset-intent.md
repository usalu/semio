# Bounded physical current reset intent required

## Finding

The cache is not corrupt. Every real capsule under `.cache/b/{r,t,g,d,p,o,n,l}` holds a regular `image.json` (nlink 1, same device, 304 to 315 bytes, bound 4096) and no `.reset.json`.

The failing path is inside the frozen source snapshot of the run, `~/.l/3f08/s/repo/.cache/b/l/image.json`. The snapshot is built by `landLinkWorkspaceV1` and `landMirrorDirectoriesV1` (`🏗️build/🚉️land`, policy `mirrors: {".cache": 3}`). It mirrors `.cache/<a>/<b>` as real folders and links every entry below them to the live tree (`image.json`, `fixed.dmg`, `m`, `boot-recovery`, and the lease databases in `b/c`).

`repo cargo` now runs inside such a snapshot by default (`snapshotDueV1`, `defaultMode: on`), so `repositoryCacheBudgetV1(workspace)` resolves every partition path inside the snapshot. The physical custody laws refuse symbolic links by design, so each of them fails on its link in turn:

| Order | Law | Message |
| --- | --- | --- |
| 1 | `readInactivePublicationDataV1` (reset module) | Bounded physical current reset intent required |
| 2 | resource lease database | Invalid resource lease database `.cache/b/c/*.sqlite` (symbolic link) |
| 3 | `readNativeImageRetirementFileV1` | Bounded original image retirement record required, for `.cache/b/l/image.json` |
| 4 | `requireNativeStoragePathV1` | Native storage path escapes enforcing boundary, when only part of the paths were mapped to live |

This also explains the error reported for another agent's runs: "Native storage path escapes enforcing boundary" and a shared-store entry at `.cache/b/l/image.json`. They are the same snapshot-link cause, not corrupt state.

Runs 1 to 3 (before about 10:28) were not frozen. `workspaceOfFrozenOriginV1` and the frozen workspace acceptance are another agent's uncommitted work in progress.

## Changes

Both throw sites now name the offending path and what was observed:

- `...⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts` (reset intent): partition, entry path, kind, nlink, device, volume, size and maximum.
- `...native-build/💾️storage/📄️retirement-file/🟦️.ts`: path, symbolic link or file, nlink, size and maximum, for both the invalid bound and the invalid record.

I tried mapping the partitions to the live root through the snapshot receipt. That moved the failure from law to law (the table above) without converging. It needs one agreed seam: either the snapshot resolves cache capsules at the live root for all storage laws, or the mirror depth and law boundary change together. I reverted it, and it belongs to the owner of the snapshot work.

## Workaround

`SEMIO_SOURCE_SNAPSHOT_MODE=off` runs the command live (documented in `snapshotDueV1`). All verification below uses it.

## Results with `SEMIO_SOURCE_SNAPSHOT_MODE=off`

- Compile fix in `📝️registered-edit/🦀️.rs` line 1113: `assert_eq!` compared `PdfSnapshot` with `&before`; now compares with `before`.
- native-7 (`window_view_actions_settle`): compiles and runs, then FAILS in the test: `zoom-in settlement refused ... interactive-job.publication-stalled: typed operation 'zoom-in' advanced 4096 publication units without moving its ladder`. This is the wanted product bug.
- (a) `text_layer thumbnail window_view_actions_settle`: 2 passed, 2 failed (`native-8a.log`).
  - `text_layer_and_thumbnails_of_the_thesis_stay_within_the_window_budget_on_every_page`: `pdf.thumbnails.args` "thumbnail strip admission failed" at line 239, then a UI arena "descendants remain borrowed" error on unwind.
  - `window_view_actions_settle...`: the stall above.
- (b) `semio-plugin-tests-06 the_draft_editor_keeps_its_inputs_over_a_long_history`: not reached. `generated-source:styling-tokens` fails twice with `lstat .cache/b/d/m/j/98bcd02f92e33a230c9a/bindings.json: no such file`. That dependency generation directory was being modified concurrently (mtime 10:57) and has no `bindings.json`.
