ready to land: WM1 (/Users/ueli/semio-wave-sp/1205/WM1/stage, 15 files, after H448a11,ST1, queued last, precheck 'WM1 OK'; tests green, stage-restricted tsc 0 errors in the touched modules).

# WM1: the land's rebase merges disjoint-word edits of adjacent lines (typed `clean | refined | conflict`)

## 1. Measurement (before any code)
Source of conflicts: the 12/03-12/05 restages. Every stage X that was restaged to its successor X' on a moved live tree is one real three-way merge per moved path: (X tree, X base, live = X' base). 398 such merges (`T/🧰️scripts/WM1/measure.py`).

| | merges | stages |
|---|---|---|
| git merge-file clean | 357 | |
| git merge-file conflict (what the land, `--rebase`, the precheck, `pick-batch.py` and `repo stage chain` refuse) | 41 | 25 |
| of those: the two sides changed disjoint token ranges (**refined**, resolves) | **19 (46 %)** | **11 (44 %) fully clear** |
| of those: true overlap, stays a conflict | 22 | 14 |

The 22 real conflicts hold 29 conflicting groups: 13 both sides insert at one point (order ambiguous), 12 both change the same token range, 2 touch (two adjacent changed tokens), 2 too far apart (token edit limit). Regression check on every git-clean merge (357, all sizes): the new merge is clean with the same bytes as git in 357 of 357.

Today's precheck (same live tree, the old git run vs the new run on the same queue, 183 stages):
- stages flagged: 26 -> 21; direct `conflict:` rows 10 -> 6; `chain-conflict:` rows 24 -> 19.
- cleared completely: SR2i, WS1e, F3b7, RT1f, LB1b (adjacent edits of different words). Newly flagged: none.
- left: GI1g flow, F3b1, MM1c-a7, SI1f, BS1b (schema, batch) and H461h gate: true overlaps. WM1 itself stacks on H448a11 and ST1, not on BS1b/IN1b: BS1b has two true conflicts with live (batch lines 176-182, schema line 220: `conflict` under the new merge too), so a stage chained on it could never get `precheck OK`; BS1b's restage absorbs WM1's changes with the refined merge.

## 2. Design
`mergeRefinedV1` in the owning module `🔁️replica/🔀️merge` (the in-house Myers line merge the replica apply already uses; the land used `git merge-file`):
1. line merge (`mergeTextV1`, unchanged semantics: clean merges equal `git merge-file`);
2. every group of lines both sides changed gets a second try on tokens (word runs, space runs, newline, single marks): the two token diffs are merged only when their ranges are disjoint. Overlap, two changed ranges that touch, and two insertions at one point stay a conflict (ambiguous). An insertion next to a change is ordered (disjoint ranges).
3. typed answer: `clean` | `refined` (+ number of refined groups) | `conflict` (+ hunks: line in the merged text, lines each side holds with the shared head and tail trimmed as git does, or the reason binary / too-large / too-different).
Gates verify every land after the merge as before: refined bytes go through the same recheck (a rebased staged file is a changed staged path, so the touched gates run again) before anything is applied.

## 3. Implementation (no flag, no old path)
- `🔀️merge/🟦️.ts`: `mergeRefinedV1`, `mergeFavouringOursV1` (the keep-going merge, replaces `git merge-file --ours`), `mergeGroupV1`, `mergeTokensV1`, `MergeRefinedV1`, `MergeHunkV1`.
- Land: `landMergeGitV1`, `landHunkV1` and the "no merge tool" state are gone; `landMergeV1 = mergeRefinedV1`; `landRebaseV1` returns `refined`; `landSettleBasesV1` returns `refined`; `LandResultV1` / `Result` schema carry `refined` (paths whose rebase went below the line, absent when none) and the batch result copies it per stage; notice text `rebase.refined` (en, de); `rebase.unavailable` removed.
- `repo stage chain` (ST1, queued): `⛓️chain/🧮️apply` uses `landMergeV1` and `mergeFavouringOursV1`; no `git`, `chain.merge-unavailable` removed (key, test row).
- Precheck: `precheck/refined_merge.py` (the Python reference, byte-identical to `🧪️tests/🐍️oracle.py` except `merge_files`) is used by `precheck/conflicts.py` and `H403/pick-batch.py`; originals saved in `🗑️generated/WM1/*.before-WM1.py`. Until WM1 lands the ticket copy is the one file the train imports; afterwards point both scripts at the product oracle and delete the copy.
- Oracles: `🧪️tests/🧫️fixtures/🔣️refined.json` (17 vectors, schema `RefinedFixture`) is the one shared vector file: TS merge, favour merge, Python oracle and `git merge-file` (clean vector = git bytes, refined vector = line conflict for git) all judge it; plus 400 seeded random triples TS vs Python, hunks included, and clean = git.

Files (15): merge module `🟦️.ts`, `🧪️tests/🟦️.ts`, `🧪️tests/🐍️oracle.py` (new), `🧪️tests/🧫️fixtures/🔣️refined.json` (new), `🧬️schema/🔣️.json`; land `🟦️.ts`, `🧭️flow`, `🧺️batch`, `🧬️schema`, `📖️texts`, `🧪️tests/🟦️.ts`, `🧪️tests/🌊️drift/🟦️.ts`; stage-run `⛓️chain/🧮️apply/🟦️.ts`, its `🧪️tests/🟦️.ts`, `📖️texts/🔣️.json`.

## 4. It works
- Real conflicts of today: the new merge turns 4 of 10 direct conflicts and 5 of 24 chain-derived ones clean (5 stages fully OK), see section 1; historic restages: 19 of 41 git conflicts (46 %).
- Land path (drift test): a peer edit of the next line during the gates is rebased token by token, the gates run again, the land JSON carries `refined: ["lib/a.ts"]` and validates against the schema; the same word edited by both stays `refused`, nothing applied.

## 5. Proof (through `proof-slot.sh WM1`, nice 15, direct bun `--timeout 120000`, pinned python 3.14.4, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`)
Overlay: live (symlinks) + APFS clones of the land and merge module dirs + ST1's land files merged on live (ST1 is not landed, its chain module uses the changed API) + WM1; only paths below the overlay were written, no hard link; overlay deleted.
- merge module tests: 15 pass 0 fail (vectors in TS, favour, Python oracle, git merge-file; 400 seeded random triples TS == Python incl. hunks and favoured text, every clean = git; 125 refined / 65 conflict / 210 clean of the seeded set; 20k-line file with adjacent edits refines in < 1 s).
- land drift tests: 12 pass 0 fail (adjacent-line peer edit -> landed, `refined: ["lib/a.ts"]`, schema valid, gates re-run; same word -> refused, nothing applied; line-mergeable edit -> `rebase.merged`, no `refined`).
- stage chain apply tests (ST1): 22 pass 0 fail. Land tests filtered on rebase/merge/new file/stale/base (incl. the git + Python oracle of new-file bases, unchanged cases): 13 pass 0 fail of 76.
- tsc (`tsconfig.wm1.json`, `files` = the 9 touched TS files + merge module, whole importing program): 0 errors in 🚉️land and 🔀️merge; 74 error lines elsewhere, all in host-capacity (`observedTree`, `sample` null), not touched by WM1.
- Not run: the full land test file and the whole-chain overlay (`repo stage chain WM1`): BS1b and IN1b are not in its chain (see section 1).

## 6. Notes for the train
- Until WM1 lands the train imports the ticket copy `precheck/refined_merge.py`; after it lands, import `🧪️tests/🐍️oracle.py` from the product tree and delete the copy. `selftest-batch.py` fails at `pick(...,{"B"})` (solo ordering) with or without WM1: not mine.
- The 13 insert-insert groups (both sides add a row at one point) are the largest true-conflict class left. A union merge of two whole-line insertions would resolve most, but their order is ambiguous: not done here.
- `git` is no longer a dependency of the land's rebase, of `repo stage chain` or of the precheck.
