# Journalled versions that are neither live on the hub nor an ancestor of live (23 December, ~23:10)

Script: `dropped-classify.py`. Classes: (a) contained in live, (b) merges cleanly, (c) real conflict or cannot be judged, (d) deliberate skip.

| window (loser's time) | rows | a | b | c | d |
|---|---|---|---|---|---|
| last 3 h | 150 | 2 | 59 | 81 | 8 |
| last 24 h | 17,371 | 6 | 70 | 132 | 17,163 |
| all | 189,051 | 16 | 181 | 3,065 | 185,789 |

(c): 1,450 no common base, 1,412 content no longer in the store, 183 conflicting regions, 18 live not in journal, 2 others. (d): 185,745 generated or lock files, 44 deleted later by their machine.

Full (b)/(c) list (3,246 rows: path, both hashes, machines, times, base): `~/.local/share/semio/unpublished-edits-dropped-2026-12-23/dropped-b-c.json`. Their 2,907 contents still in the store are in the roots list.

## Cargo.toml merges placed in the hub's live tree (parse checked, not compiled)
22 files merged, 19 cleanly and 3 as union of one region (equation, flow, forms add-question).
Not merged: claimed by another agent (5 manifests, among them norm and semio); no common base (flow retained package, flow package, space).

Nothing else of (b) was merged.
