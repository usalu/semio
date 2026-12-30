# Session hvac: rows 54 to 75

One Fable 5.2 medium author per row, launched together. Open request: `publish.ts:59` (tags are objects), see `requests.md`.

- 21:40 `publish.ts:59` fixed by the parent session.
- 21:40 to 21:46 Fable usage limit (429) stopped rows 56, 57, 59, 60, 63, 64, 65, 67, 69, 73.
- 21:46 "Slow down" from the dev: at most 2 agents at a time. Running: 54, 62. All others paused with their context saved; resume one when one finishes, in row order: 55, 56, 57, 58, 59, 60, 61, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75.

| row | agent to resume |
|---|---|
| 54 | aba20e434fafacd55 |
| 55 | a2f6144e4ea7caaea |
| 56 | ab5fd87a7060c5f66 |
| 57 | a58ba41b3e96d334d |
| 58 | ad944acf2dc4be9bc |
| 59 | ae58357f12180f284 |
| 60 | a269fd30f4dd42908 |
| 61 | a2e0f2b402a795b5c |
| 62 | abc2e14ecb52d4b74 |
| 63 | a25565aa038b489fd |
| 64 | a003c1670ebffba48 |
| 65 | ad8bdab59424dc54f |
| 66 | a3851813d5c524849 |
| 67 | ad2c283cde83e3160 |
| 68 | ab3997a898e4550cf |
| 69 | a81ce92188e7575ed |
| 70 | adf97f3f037fdb2e1 |
| 71 | afb5b6867cf739fac |
| 72 | a1842bf4e2343871b |
| 73 | a8a3d7419d55da35e |
| 74 | a4c1ce486e91df238 |
| 75 | a748ab9c106a2cfd9 |

- Correction from the dev, "Dont interrupt any work" (replaces the 21:46 entry): stop no author. Resumed: 55, 58, 61, 66, 68, 69, 70, 71, 72, 74, 75; 54 and 62 never stopped. Waiting (stopped by the usage limit), one resumed each time another author finishes, in row order: 56, 57, 59, 60, 63, 64, 65, 67, 73.

- The weekly limit stopped all 13 running authors before 22:00; it is reset now. New rule from the dev (replaces all earlier pacing): one author at a time, the one closest to published first. Order: 69, 72, 61, 74, then the others by progress.

## Accepted

- 69 used-gasketed-plate-exchanger: published, catalog-only `VALID`, check `✓`; all scales in 2D and 3D, all poses, all clips, thermal and structure looked at. No defects. Noted: blanks stand for the pipe flanges when reinstalled.

## Sent back

- 72 used-control-cabinet: published and valid, but label ghosts, rivet holes and scuffs named in the texts are missing in 3D at 1:50 (rule added to `brief.md` during the run), and outer door devices show through the open door in the 2D front view.
- 69 used-gasketed-plate-exchanger: to be brought to the same new rule (rust, lime and paint chips named in the material titles are in 2D only) after row 72.
- Rule corrected by the parent session: surface marks may stay 2D only, only marks that change the form must be in 3D. 69 stays accepted and is not reopened. 72: the open-door front view remains to be fixed.
- New rule in `brief.md` ("Sources: never claim"): passed to every author on resume.
- 72 used-control-cabinet: ACCEPTED after rework. Catalog-only `VALID`, check `✓`; all scales, poses in 2D and 3D looked at. The rig changed with the rework (new bones `door-face`, `door-inside`; panel and lamps moved 35 mm): style renditions must use the current file. Residue: a 30 mm strip of the isolator knob in the open-door front view (paint order limit, reasons in the report).

## Hold

The parent session holds this list: the weekly Fable limit does not cover all rows. 61 finishes and is reviewed, then no further author starts until the parent writes again.
Order on continuing, one at a time: 74, then by saved progress 58, 62, 66, 71 (author script exists), then 54, 55, 68, 70, 75, 56, 57, 59, 60, 63, 64, 65, 67, 73 (no files yet). Agents to resume are in the table above; each needs: re-read only "Differences from W/brief.md" in `brief.md`, fix in batches, print last lines only.

- 61 used-splitter-silencer: ACCEPTED. Catalog-only `VALID`, check `✓`; all scales, poses in 2D and 3D, clips, thermal and structure looked at, including the sheets its author had not opened. Limits: plain box at 1:500; the air stream uses the `hydronic` thermal model.

State: 3 of 22 published and accepted (61, 69, 72). 19 on hold, next is 74.
