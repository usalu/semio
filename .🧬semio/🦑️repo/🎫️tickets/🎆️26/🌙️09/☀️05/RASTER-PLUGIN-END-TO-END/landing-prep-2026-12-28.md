# Landing preparation of candidates 3, 4, 5 (28 December 01:35; nothing written to live)

## build-owners.json
Generated: `repo run repo-policy:verify-build-owners-sync` derives it from the manifests in the tree (`📚️library/🏗️build/🕸️graph/🧾️registry-consistency`; `catalogProviders` is authored by hand). The repo's own check, run read-only (`owners-check.ts`), reports eight raster crates in live as `cargo-without-row`: the commands `🖊️stroke`, `🖊️stroke/🧵️work`, `🪜️commands-3` and the test crates `documents`, `load`, `mounted-fixtures`, `photo`, `reopen`. All eight manifests exist, so the generator gives the rows (our 38 lines) back; until it runs, live lacks them and `~/.l/raster/check` has them.

**Do not run the sync as things are:** a full copy of the tree, `view/` at the repository root (1.5 GB, created 27 December 19:15, not written by this agent), is inside what the generator walks; 90 of its 98 raster findings are under it.

## Conflicts on live
Candidates merged in turn: 3: 291 files, 286 clean; 4: 73, 70 clean; 5: 71, 65 clean. 14 conflicts.

| Cand. | File | Owner | Proposed resolution |
|---|---|---|---|
| 3 | `R/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs` | a5124e75a1a686cb5 | live = release copy; take the compile copy (it was built on it) (1 overlapping hunk(s)) |
| 3 | `📋️build-owners.json` | lead (manifests) | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 3 | `🧰️framework/Cargo.toml` | lead (manifests) | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 3 | `FW/🖱️ui/🎬️scene/📄️documents/🟦️.ts` | ae26c5eb8112e9deb | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 3 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx` | ae26c5eb8112e9deb | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 4 | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml` | lead (manifests) | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 4 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📐️picture-limit/🟦️.ts` | ae26c5eb8112e9deb | live = release copy; take the compile copy (it was built on it) (1 overlapping hunk(s)) |
| 4 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📐️picture-limit/🧪️tests/🟦️.ts` | ae26c5eb8112e9deb | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 5 | `R/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs` | a5124e75a1a686cb5 | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 5 | `R/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🧪️tests/fit.test.ts` | a5124e75a1a686cb5 | candidate removes it; live edited it: owner decides (removed by the candidate, edited by someone else) |
| 5 | `R/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🧪️tests/🦀️.rs` | a5124e75a1a686cb5 | three-way by hand: base = candidate base, keep live's newer lines (2 overlapping hunk(s)) |
| 5 | `R/🧬️schema/📢️fault-notices/🦀️.rs` | a5124e75a1a686cb5 | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |
| 5 | `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` | a5124e75a1a686cb5 | three-way by hand: base = candidate base, keep live's newer lines (3 overlapping hunk(s)) |
| 5 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` | ae26c5eb8112e9deb | three-way by hand: base = candidate base, keep live's newer lines (1 overlapping hunk(s)) |

## What belongs together
1. **Features: candidates 3 (brush dynamics, asset-backed lookup table, engine tiles) and 4 (PSD).** Separable; each lands from its frozen trees.
2. **Candidate 5** (editor library split, SVG import, fresh-document layer, limits). **Cannot be separated:** the limits layers were frozen into it and write 23 of its files, several in the same hunks as SVG and the fresh document. It lands as one set, or the limits are redone on top, which is more work than it saves.
3. **Later changes in the compile copy on candidate files** (24 files), made after the freezes: not in any candidate yet.
4. **Blob list / browser cache** (`cap.patch`, 19 files, 6 of them also candidate files): its own set.
5. **Storage groundwork, last:** 150 files differ from live that no patch list or freeze names (written 28 December 00:00 to 01:59; mostly store and blob cache, document history, replication byte references, owned raster host, editor). Their authors have to name them before this set can be frozen; it cannot be told apart from 3 by path alone.

Lists: `🗑️generated/conflicts.json`, `split.json`, `layers.json`.

## Waiting with the next release-source merge
a550e0532e97007b8's authored descriptor pair: copy `~/.l/raster/keep-relink/describe/{🔣️.json,🛂️.descriptor.semio}` into `🌎️hub/🧩️compositions/🖨️raster/🧩️component/`.

## 01:43: `view/` moved, registry rows in live

`view/` and `mk/` (ours, moved to `~/.l/raster/stray-2026-12-27`) have not come back. A read-route sample of 90 files of `view/` and its top manifests finds none on the hub. The repo's check now walks no copied tree (33 findings, all eight raster ones real).

The sync was **not** run: besides our 8 missing rows it would also act on 25 findings that are others' (2 rows naming missing roots, 11 rows shadowing a project, 1 missing package, 11 projects without a row). Our eight rows were added by hand (`owners-2026-12-28`, rows copied from the release copy, back-out restores the file exactly); afterwards the check reports 25 findings, none raster.

Another stray, not ours to judge and left alone: `Users/ueli/Documents/semio/…` at the repository root (268 kB, a path written relative to the root).

## Unnamed files, first answer (01:48)

`storage-files-a5124-2026-12-28.md` names 19 of the 150: 10 other, 7 storage, 2 blob list. The rest is open (the browser blob cache of section 12 and section 14 belong to a-cache and a3df1befa19be0d6d, as a5124e75a1a686cb5 says). a5124e75a1a686cb5 also has later uncompiled work in the compile copy (command page batching, SharedRasterImage, byte channel) that is in none of these sets.

## Unnamed files, second answer (a3df, 01:50)

`storage-files-a3df-2026-12-28.md` lists 158 files by path: 136 of the 150, the rest added to `second` after the count.
All 19 of a5124's files are among them, so the two lists do not add up: a3df took over a5124's hand-over. 14 of the 150
are not a3df's; that file's last section names them. a3df asks that none of its set goes to live or `check` before
`second` compiles and its tests pass.

## 01:50: notices files in `check`

By the coordinator's word, `a3df-notices-2026-12-28` (framework-notices fixture row and schema prefix for
`document.archive-full`; test data only) is in `~/.l/raster/check` too. The TypeScript notices test passes 5/5 on `check`
and on live; the Rust twin was not run. Nothing else in `check` changed. Back-out there:
`land.py a3df-notices-2026-12-28 --root ~/.l/raster/check --partial --back-out --write`.

## The 14 files a3df does not claim (a5124's answer)

10 are a5124's ("other", raster text-size limit): exactly the lines now in `storage-files-a5124-2026-12-28.md`; its 9 storage
lines went to a3df. 4 have no confirmed author: the raster import-rebase test, `🏪️store/🧹️free-space/🦀️.rs`,
`💾️saved-state/📏️document-size.ts` and the `🎟️fixture-dispatch-steps-and-document-loading` laws. a5124 reads
`fixed-capacity-audit-2026-12-28.md` as pointing to a4c389e2ebcb05755 for the first three (not asked yet); the fourth is
also in the l2/l3 landing lists.

## Split complete: the last four files (a4c389's answer, about 01:55)

All four are a4c389e2ebcb05755's, so the 150 are a3df 136, a5124 10, a4c389 4.

| File (in `second`) | Set | What to take |
|---|---|---|
| raster `🔁️import-rebase/🦀️.rs` | release fixes, plus one test for "Free up space" | Only add `freeing_space_interrupted_at_any_turn_leaves_the_old_or_the_new_document`. **Never take the file whole:** `second` lacks two tests that `check` and live have (`a_large_document_is_saved_and_reopens_as_itself`, `a_stack_past_its_bound_is_refused_and_the_saved_document_stays`, helpers `reopen_*`); why is unknown. |
| `💾️saved-state/📏️document-size.ts` | release fixes, already there | Nothing: a4c389's edits are in all three trees; the lines where `second` differs are older. Keep the `check`/live version. |
| `🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` | release fixes, already there | Nothing: its part is in all three; `second` only lacks the `HostWorkerTurns` items `check` and live have. Do not drop them. |
| `🏪️store/🧹️free-space/🦀️.rs` | "Free up space", a feature of its own | The file, `pub mod free_space;` in `🏪️store/🦀️.rs` (after `pub use semio_os_store_text_io::text_format;`), and the test above. Not compiled; no command or dialog calls it. |

Also only in `second` and a4c389's, outside these four: typing commit rebase with its writer law (`typing.py`), thumbnails
from screen (`screen-thumbs.py`), clamped notice (`clamped.py`), scripts in the ticket `stale-frontier-2026-12-28/`.
