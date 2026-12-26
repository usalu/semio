**view: frozen** (25 December 06:05, live-tree session; opened again only for a compile fault, by that session)

The first line decides whether `.cache/live-tree/view` may be written; `view-may-write.py` reads it. The last files put in are listed in `live-tree/view-closing-files.txt`.
Build copy: digest 385c4ab43128ded3743a8ea7ee8b9166f953a3a41d5be2a8cf314078243dcc85, 25 December 06:02.

## The frozen state

| Digest of | SHA-256 |
|---|---|
| every source file of `.cache/live-tree/view` (`view-digest.py`, 177,746 files: .rs .ts .tsx .json .toml .wit .lock .mjs .js .py .sql; without `target`, `node_modules`, `.cache`, `.git`, `.🧬semio`, generated folders) | `2279597f039b25e18f6c8b317c911e106494467134e45bb7b9f15615b8cbd2a2` |
| the fleet's copy of the view, taken 06:02 (`report-live-tree.md`, `🗑️generated/fleet/gateway.digest`) | `385c4ab43128ded3743a8ea7ee8b9166f953a3a41d5be2a8cf314078243dcc85` |

The two are computed differently and are not expected to be equal. The landing list is made from `live-tree/rehearsal-build.tsv`. To see whether the view changed since: `python3 view-digest.py compare` (names every added, removed and changed file; the per-file list is `🗑️generated/view-digest-view.tsv`).

## Check summary (jobs agent, 25 December)

`freeze-check.sh --before-build` ran in one pass on the view as of 05:03 (digest `1fb2c56e9c8c86b0…`):

| Check | Result |
|---|---|
| Declared arguments | 0 errors, 0 warnings |
| `--locked` | root, framework, hub pass; `✏️s` known, not built (older than our work, needs packages this Mac's index does not know) |
| State parts | 13 of 13 answered by the guest |
| Lost names and lines | all judged and recorded with a reason in `lost-features/accepted.json`, except the export paging, which was not yet in the view |

Since that run exactly 16 files differ (12 changed, 4 new), and they are the 16 of `live-tree/view-closing-files.txt` (export paging 7, limit laws 9); nothing else was added, removed or changed. The export paging files compared are identical to live-next, and the lost lines that were its gap are present or replaced by its page-size correction. The full check was not run again after these 16 files.

What the judgments rest on: the bulk of them on publication history (`lost-features/history.py`: no publication without a base or on an older one dropped the lines), not on reading every line. That method cannot see a line removed by someone whose base still had it.

## Results on the frozen state (live-tree session, so far)

- Gateway groups a and b compile.
- `limits-lowpoly`: 5 of 5 green.
- `limits-stdio` and the two components (lowpoly, stdio binary): running when this was written.

## Deliberately outside the view

- The history preview files of the store (replay work of 25 December, "after the build"): `derived-replay/history-preview`, its law and the fixture key `maximumPollsPerNestedStep`.
- `preview-turns`: applied nowhere.
- `undo-other-writers` and `codec-image`: dropped from this build.
- `guest-printed`: after this build.
- The two laws of `after-build-laws/apply.py` (playbook matrix rows, cad argument labels): in live-next only.
- Forms' command `openFill`: only in the live tree; the landing must not overwrite it.
- `keepCarriedSourceV1` in the remote-operation client: held for the owner of the file; it may explain requests whose source was gone.

## Known reds

- Store laws under small grants (one follow-up, "replay under small grants" in `merge-state.md`; production grants pass).
- The cost of opening a document grows with the length of its history.
- The forms `commands-exchange` tests lack `serde_json` (test code only).
- The forms unit tests (`…-forms-forms-tests-3`) mount the xlsx test but the view's manifest lacks `semio-s-artifact-stdio-xlsx-base` and `-xlsx-base-model`, so that test target should not compile (test code only; live-next has both; merge agent, `merge-state.md`, "After the build", which also notes the wfc bitmap tests' `image` dev-dependency).
Opened once after that copy, for one file: 📇️registry/🎮️playground/🧭️session/🟦️.ts (rows declared twice, TypeScript only). Live's text replaces it (corrected there by the coordinator on 24 December, 20:10); the build copy above still holds the old one.
