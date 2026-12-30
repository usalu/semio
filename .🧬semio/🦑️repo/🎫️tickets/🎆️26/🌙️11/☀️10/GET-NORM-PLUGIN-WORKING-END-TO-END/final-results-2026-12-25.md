# End state test pass, 25 December

Frozen copy after `next-state.sh final` (all patches, up to reach-law-2 and the din16798 follow-up files; reach-law-3 applied after EN 1998). Differences to live: `final-differences-2026-12-25.md`.

## Non-editor tests

| Crates | Passed | Failed | Remaining reds |
|---|---|---|---|
| shared (first run) | 1053 | 6 | see below for the repeats |
| app-surface after reach-law-2 | 563 | 2 | shell-hooks Enter (known, desktop only) |
| compliance, case-kit, viewport3d | 158 + 62 | 0 | |
| ISO 16757 | 85 | 6 | SQLite laws "ISO intrinsic role is absent" (known) |
| EN 1990 | 337 | 2 | replay_preparation_physical (permanent); stale spr asset, renewed, examples 18/0 |
| EN 1991 | 330 | 1 | golden scene, released (> 9999 %) |
| EN 1992 | 414 + 183 | 1 | scene drag budget (oracle unit fault fixed) |
| EN 1993 | 639 | 0 after repeat | checks-laws 191/0; golden released (f_u = 490) |
| EN 1994 | 474 | 0 | |
| EN 1995 | 380 | 1 | scene drag budget |
| EN 1996 | 420 | 1 | scene drag budget |
| EN 1997 | 399 | 1 | scene drag budget |
| EN 1998 | 472 | 1 | pier colouring, fixed: scene 107/0 |
| EN 1999 | 377 | 2 | stale pack (renewed, root 178/0); scene drag budget |
| din16798 | 277 | 4 | repeat of checks, scene, mutations, root 260/0; golden released |
| din18599 | 253 | 0 | |
| din4108 | 193 | 0 | |
| vdi3805 | 378 | 0 | |

## Editor, integration, handcrafted, viewer (binaries from before reach-law-2 or -3)

- All viewers green.
- Reach law reds (to repeat after the cores): EN 1990 (7), EN 1991 (4), EN 1993 (1), EN 1995 (2), EN 1996 (55), EN 1997 (3), EN 1998 (4), din18599 (24).
- EN 1993 slow editor laws 49/0. din4108 editor 57/7: the known evaluation_work laws.
- ISO editor 63/1 (prop-dn and prop-width without properties section), integration 48/0.
- EN 1999 integration 56/1: the stale pack, renewed afterwards.

## Open

- Session constructor laws (spatial-kernel `🏗️construction`): both fail ("funded capture close must advance", "funded partial constructor close must advance"); sources equal live. Run through a scratch package because the `✏️s` workspace does not resolve offline (plist).
- Drag budgets: quiet repeat at the very end.
- Probes for EN 1991 and EN 1994 in the end state.

## state of 27 December

Measured on the released state of `~/norm-frozen` (28 December, 01:00-02:20, arm64 Mac, 16 GB).

### Tests

- EN 1997 (model, checks, checks-catalogue, checks-geotechnics, root): 284 pass, 0 fail (the 7 first-run reds were `bun` missing from the runner PATH).
- Mounted refusal laws of EN 1993, VDI 3805, ISO 16757: 1/0 each (VDI 3805 test corrected to `catalog.products`).
- DIN 18599 descriptor registers: 1/0.
- Reach laws: EN 1992 33/0, 1993 23/0, 1994 32/0, 1995 23/0, 1996 22/0, 1997 18/0, 1998 18/0, 1999 24/0.
- DIN 18599 reach 20/1: the 24 monthly climate numbers have no field within three steps (real gap, fixed in the next version).
- DIN 16798 17/1 and DIN 4108 23/2 in parallel runs: the room/layer table check ran while the evaluation was unfinished (test timing; test fix in frozen, not yet verified). DIN 4108 also: `funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo` (known, empty zones WorkLimit, the page does not use that command).

### Probes (senseless values over the largest example documents)

| Norm | false passes | unfinished documents | notes |
|---|---|---|---|
| EN 1991 | 0 | 0 | snow guard, roof pitch 150000 deg: unverified, computed below 0 |
| EN 1993 | 0 | 0 | 14 row kinds compute below 0 for negative inputs (unverified); steel showcase: `parametricSections.0.width`, `.height`, `.flangeThickness` and `builtUpMembers.0.chordDepth` at extreme values make one unit run 6-9 s |
| EN 1994 | 0 | 0 | 5 rows report a negative utilisation or computed value for negative inputs (unverified) |
| EN 1997 | 0 | 0 | 27 row kinds compute below 0 for senseless inputs (unverified) |

### Drag budgets

Quiet machine (no builds, one test at a time, each law three times). Unoptimised test build (dev profile, calculation crates at opt-level 2). All laws passed in all three rounds; nothing failed quietly. The load is the 1 minute average read after each norm (it includes the run itself).

| Law | p50 ms (median of 3) | p95 ms (median of 3) | worst p95 | budget ms | load |
|---|---|---|---|---|---|
| en1990/scene-cold | 143.2 | 143.2 | 147.7 | 20000 | 3.4-5.8 |
| en1990/scene-drag | 14.3 | 16.8 | 17.1 | 240 | 3.4-5.8 |
| en1990/scene-commit | 20.8 | 121.2 | 162.8 | 8000 | 3.4-5.8 |
| en1991/scene-cold | 39.7 | 39.7 | 43.4 | 20000 | 3.4-5.9 |
| en1991/scene-drag | 4.1 | 4.4 | 11.0 | 240 | 3.4-5.9 |
| en1991/scene-commit | 7.3 | 29.6 | 49.7 | 8000 | 3.4-5.9 |
| en1992/scene-cold | 1451.8 | 1451.8 | 1461.1 | 20000 | 3.1-4.6 |
| en1992/scene-drag | 70.3 | 72.6 | 77.7 | 240 | 3.1-4.6 |
| en1992/scene-commit | 1515.3 | 1859.4 | 1863.2 | 8000 | 3.1-4.6 |
| en1993/scene-cold | 63.5 | 63.5 | 74.8 | 20000 | 3.1-4.6 |
| en1993/scene-drag | 6.6 | 7.0 | 8.9 | 240 | 3.1-4.6 |
| en1993/scene-commit | 63.8 | 72.0 | 102.1 | 8000 | 3.1-4.6 |
| en1994/scene-cold | 262.5 | 262.5 | 265.4 | 20000 | 2.9-4.6 |
| en1994/scene-drag | 14.0 | 14.5 | 14.5 | 240 | 2.9-4.6 |
| en1994/scene-commit-evaluation | 9.2 | 28.8 | 29.7 | 8000 | 2.9-4.6 |
| en1994/scene-commit | 21.3 | 198.7 | 200.6 | 8000 | 2.9-4.6 |
| en1995/scene-cold | 87.3 | 87.3 | 87.7 | 20000 | 2.9-4.4 |
| en1995/scene-drag | 11.9 | 12.3 | 13.8 | 240 | 2.9-4.4 |
| en1995/scene-commit | 112.7 | 138.3 | 146.5 | 8000 | 2.9-4.4 |
| en1996/scene-cold | 481.9 | 481.9 | 488.4 | 20000 | 2.9-4.2 |
| en1996/scene-drag | 21.5 | 22.3 | 24.6 | 240 | 2.9-4.2 |
| en1996/scene-commit | 152.7 | 355.3 | 368.0 | 8000 | 2.9-4.2 |
| en1997/scene-cold | 568.4 | 568.4 | 611.8 | 20000 | 3.6-5.0 |
| en1997/scene-drag | 25.0 | 28.8 | 50.2 | 240 | 3.6-5.0 |
| en1997/scene-commit-evaluation | 65.5 | 103.9 | 110.9 | 8000 | 3.6-5.0 |
| en1997/scene-commit | 104.0 | 617.8 | 640.7 | 8000 | 3.6-5.0 |
| en1998/scene-cold | 921.9 | 921.9 | 1054.7 | 1000 | 3.4-4.6 |
| en1998/scene-drag | 76.5 | 81.5 | 85.2 | 12 | 3.4-4.6 |
| en1998/scene-commit | 123.6 | 132.7 | 159.3 | 400 | 3.4-4.6 |
| en1999/scene-cold | 238.8 | 238.8 | 245.4 | 20000 | 3.5-4.4 |
| en1999/scene-drag | 15.7 | 16.7 | 17.0 | 240 | 3.5-4.4 |
| en1999/scene-commit | 419.2 | 610.6 | 624.2 | 8000 | 3.5-4.4 |
| live-scene-1000-members/cold | 696.5 | 696.5 | 814.8 | 20000 | 3.5-4.2 |
| live-scene-1000-members/drag | 38.7 | 52.3 | 72.5 | 250 | 3.5-4.2 |
| diagram-memo/cold | 0.0 | 0.0 | 0.1 | 20000 | 3.5-4.2 |
| diagram-memo/drag | 0.0 | 0.0 | 0.0 | 240 | 3.5-4.2 |
| diagram-memo/repaint | 0.0 | 0.0 | 0.1 | 240 | 3.5-4.2 |

Notes:
- The EN 1998 scene law prints release budgets (cold 1000, drag 12, commit 400 ms) and does not assert in an unoptimised build: drag p95 82 ms and cold 0.92-1.05 s are above them; against the 240 ms of the other norms the drag holds. To be judged in an optimised build.
- Slowest steps: EN 1992 commit p95 1.86 s and cold 1.45 s (evaluation plus scene of the large document), EN 1997 commit p95 0.62 s, EN 1999 commit p95 0.61 s.
- The per-editor app-surface latency bench (`latency_bench`, release budgets drag 12 ms, commit 400 ms) was not run: it gates a release build, which was not built. The app-surface budgets measured here are the live scene of 1000 members and the diagram memo.
