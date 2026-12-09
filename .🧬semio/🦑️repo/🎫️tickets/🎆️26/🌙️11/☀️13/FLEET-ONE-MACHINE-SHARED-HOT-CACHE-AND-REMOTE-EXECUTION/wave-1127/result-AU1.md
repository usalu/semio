# AU1 result (12/08 01:05): audit of lost updates by sealed-snapshot `repo land` merges

Verdict: exactly ONE loss is proven (landing TC3a dropped TP1c's hunks of `land/🔬️gates/🟦️.ts`), and it is already repaired live by AP1a2's direct apply (00:36-00:43). No other landed or rolled-back file of the repo tool closure lost a hunk. No restore stage was built or queued (nothing left to restore).

## 1. Scope and method

- Seal switch: `FI2c` (frozen implementation sealed-only, landed 12/06 13:23); first batch that started under the sealed loader after it: B152428 (12/06 15:24). Batches B113014 / B124639 (started before) are included for completeness. Stale-snapshot windows (promotions.jsonl of the implementation partition): 12/06 15:14-20:42 (frequent promotions, short), 12/06 23:18 -> 12/07 15:16 (no promotion), 12/07 16:40:51 -> 12/08 00:42 (no promotion, 8 h; the damaging window).
- Closure = the 3605 files of the newest sealed snapshot (`ac6089bd`). Landed stages from `train.log` (27 `DONE rc=0 Landed` rows since 13:00) + AP1a2 (direct).
- Evidence used, four independent ways (scripts in `T/🧰️scripts/AU1/`):
  1. **Rollback points** (`~/.l-H403/3f08bbea4d32/rollback/<id>/rollback.json` + `before/`): they record, for every landed entry, what the land tool believed live was (`before` = snapshot bytes) and the bytes it wrote (`after`). `rb.py`: in every closure entry `before == base`; chain check (same path, consecutive landings: `after(prev) == before(next)`) is violated for exactly one path: gates (`rb.py` output "STALE").
  2. **Snapshot time series**: all 13 kept snapshots (12/06 20:42 .. 12/08 00:42) hold full bytes of the closure. `sim3.py` folds, per file and per interval between two observations, the landed stages' 3-way merges (`git merge-file`, base blobs and trees of the stage dirs) onto the earlier version and compares to the later observation: all intervals with landings match except `📸️snapshot/🟦️.ts` (CH1a; actual has MORE: a later cancel-verdict edit, not a loss) and the gates/texts/batch files whose end state includes AP1a2.
  3. **Hunk presence** (`presence.py`): every added line of every landed stage's closure files must be in live unless a later landing removes it; 3 hits, all later extensions of the same line (FI2c sealed policy line, FI2c execution doc line, MR1a needs line), not losses.
  4. **Change journal** (`~/Library/Caches/semio/repo/440cffa5563d/journal`, covers 12/07 12:51 onward = whole 16:40-00:42 window): `jr2.py` lists direct edits to every landed file between snapshot and landing: none (the only edits in the window before the 16:40:51 snapshot are TH1's reverted `settled` experiment at 16:38-16:40:12). Promotion path lists (`inter.py`) show no change of any landed file between batch start and apply for 12/06 and early 12/07.
- Why `Rebased` lines are NOT the right signal: in all landed entries `before == base`, i.e. the sealed tool saw the file as unchanged against the stage base and wrote the stage content verbatim (no 3-way merge at all). The loss mechanism is therefore "stale base check passes, stage overwrites a newer live file", and is only possible when another landing/edit changed the same file after the snapshot. The rebased files that appear in `land-B*.txt` belong to rows that were requeued/refused (live untouched), see section 3.

## 2. Confirmed loss

| file | lost hunks | landing that lost them | owner of the lost hunks | state now |
|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts` | `failFast?:boolean` port + doc (line 64-65) and `if(ports.failFast===true&&rows.some(...failed))...skip.earlier-red` (line 326) | TC3a (B230935, 12/07 23:41:16; rollback point `TC3a-20261207T224116-416634`: before `8c19d8` = base, after `559134` = TC3a tree, written over live `a14672` which TP1c had landed at 19:58:12) | TP1c (B191900, 12/07 19:58; rollback `c-20261207T185806-1b6db2`, after `a14672`) | RESTORED: AP1a2 direct apply (live now `6a5680`, contains failFast x2 in gates, `failFast` in batch, `skip.earlier-red` in texts json). `sim3.py` fold TP1c -> TC3a -> AP1a2 equals the 00:42 snapshot byte for byte. |

TP1c's two other files were intact: texts json (`c5ebfe`, only later AP1a2 change) and `🧺️batch/🟦️.ts` (`0bf57c`).

## 3. Files checked and found intact (landed/rolled-back, closure files)

- Landed rows with closure files: FI2c, MR1a, RC1d, RL1b, CW1b, OPS2a, TC1q, RC1a, N7g, RC1h, TP1a, CM4r, RX4c, RC1b, CS2a, TP1c (store/batch/texts ok), LR1q, ML1a, GP1d, CH1a, TH2a, JW1b, RX3a, TC3a (gates = the loss), JW1a (B234149 00:55, journal/🟦️.ts: after `ced4d4` equals live). Each: `after` equals the next observation or only later legitimate edits; chain `after(prev) == before(next)` holds.
- N7g and CM4r have no stage dir any more; verified through rollback.json shas: N7g `after` equals the 12/06 20:42 and 12/07 15:16 and 16:40 snapshots (load.ts `3c1e05`); CM4r's schema hunk (`FaultStore`) is in the 12/07 15:16 snapshot.
- Rolled-back rows: only three real rollbacks in the window (`rollback-CM4b` 12/06 18:38, `rollback-DG1e` and `rollback-QD2b` 12/07 21:14). They restored new-file deletes and base bytes; the files they wrote back (`cache-gc/command`, `scheduler/.../identity.test.ts`) are outside the closure or equal to their base now; no revert pattern (A-B-A hash series over all 3605 closure files shows only TH1's 16:39-16:40 `settled` experiment on gates/texts/batch/vitest, which has no landing involved).
- Requeued rows listed as `Rebased ... closure file` in land txt but never landed (live untouched, e.g. bootstrap/🟦️.ts in B191731 owned by CS2d, ingress configuration/headroom closures/observation .mjs/authority in B211439, graph/load + ready schema in B234149): the live version changed by direct peer edits only, no landing wrote them.
- Not covered (no data): direct peer edits made between 12/06 23:18 and 12/07 12:51 that a landing could have overwritten (no snapshot, no journal; only RX4c 04:21 landed then, its entries `ready/🟦️.ts` + schema match their later snapshots), and the pre-switch batches B024754 (12/06 12:45).

## 4. Other findings

- `git HEAD` (12/07 12:53 commit) is NOT a faithful capture of the tree at that time (e.g. `ready/🟦️.ts` `783065` differs from the snapshots before and after, store/collector show pre-landing versions): do not use archivist commits as ground truth for this audit.
- B234149 (started 23:41 under the old snapshot, applied 00:55 after the promotion at 00:42) and B231100/B005618/B005939 use the old/new sealed image respectively; only JW1a landed in B234149 and its single closure entry is correct.
- Follow-up already in AP4 (not a loss): `recheck/liveDigestV1`, `baseline/typecheck sourceOf` still read the live tree with readFileSync.
