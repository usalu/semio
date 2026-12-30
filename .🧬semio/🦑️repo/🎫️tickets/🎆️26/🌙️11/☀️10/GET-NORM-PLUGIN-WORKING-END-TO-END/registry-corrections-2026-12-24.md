# 📇️ Corrections of the shared registry (24 Dec 2026)

Each session writes ONE patch file `registry-<norm>.patch` in this folder (unified diff against live, `patch -p1`), together with the pinned counts or tests it changes. The coordinator applies them one after the other.

Every changed value carries in its source field: document and edition, table or clause, page, and how it was read:
- `print`: read in the printed text or an official reprint (name it, for example Nds. MBl. 37a/2012, page).
- `secondary`: from a manufacturer, textbook or software manual.
- `recalled`: from memory. Never enter a recalled value that is LESS strict than the present one.

Status: a value becomes "verified" only after TWO independent readings of a `print` source (the owner and one other session or agent that did not see the owner's number first). Until then it stays unverified, so the row stays open. `secondary` and `recalled` never become verified.

No text of a standard is copied into the repository: only numbers, clause numbers and own wording.

## Requested

| Norm | Entries | State |
|---|---|---|
| EN 1991 | na-table B1, B2, C4, D1, D3, T1, T2 (German), C3, C4 (EN); c3-choice; partition band3; cpe.pitched0 zones I, J at -5° | applied in live 23:12 |
| DIN 4108 | Table 3 and Table 8 | applied in live 23:12; second reading by EN 1991 |
| EN 1994 | stud fatigue interaction limit 1.3 (recalled) | patch awaited |
| EN 1995 | insulation 0.5·h^1.4 out; floor.velocity-b | patch awaited |
| EN 1996 | m02.caps wording | patch awaited |
| EN 1999 | 6060-T6, 5083 extrusions, filler f_w by parent alloy, k_E above 200 °C (all recalled, stricter) | patch awaited |
| DIN 16798 | noise rows for bedrooms (Table B.20 / NA.11) | patch awaited |
