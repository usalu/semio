# 🚢️ Ship QA of the Remodel builds, 28 December 2026

Script: `📜️ship-qa.mjs`. Run `node 📜️ship-qa.mjs <base url> <output folder> [--only=<flow or step ids>] [--video=<file>] [--run-minutes=20]`.
Writes `results.md`, `results.json`, `console.log`, `shots/`, `downloads/`. Flows: load, sample, export, import, video, media, control, recon, reload, mesh, documents, layout.

Builds: B1 `:51801` (component 78dd74f6), B2 `:51802` (new web shell, same component). O = `🗑️generated/28/ship/qa/`. R = `~/.rb/rc-bdc1`, P = `~/.rb/pg`.
A = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `P/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Open defects, worst first

1. Include after Exclude, or a second Exclude, stops the plugin ("Plugin Recovery"; `mutation.too-large: Original member publication refused`). B1. Media panel, sample photos. `O/new-c/results.md`, `O/new-b/shots/10-media-include.png`. After "Restart plugin" the document was empty with "Reopen last document"; a page reload brought back the photos with the first exclusion. Likely owner R `A/✏️editor/🎮️commands/🖼️photos/🦀️.rs` `stored()` (`delete_asset`).
2. A saved reconstruction does not reopen: known, not measured by this run (the reload step was stopped before it could report).
3. Finished sample-photo run says "It looks good, 24 of 24, 0.2 px" while the statue in the result is mostly missing. B1, Fast preset, 109 s. `O/new-recon2/shots/05-recon-result-shown.png`.
4. Measure picks nothing: three clicks on the model, hint stays "click a first point". B1. `O/new-c/shots/15-measure-distance.png`. Likely `A/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🦀️.rs` `toolPick accept ["solid"]` or the world host pick (not verified).
5. STL round trip is 1000 times too large: export in mm, import read as m. B1. `O/new-d/results.md`. Likely `A/🚪️io/🔀️exchange/🦀️.rs`.
6. Photo rows are named `stream-…-frame-0` instead of the file name. B1. `A/✏️editor/📌️panels/🗂️media/🦀️.rs` (`ui_label(&photo.asset_id)`).
7. Crop cannot be used on the finished sample: "Propose region" is disabled, "Needs a point cloud". B1. `A/✏️editor/📌️panels/📐️align/🦀️.rs` line 125.
8. 768x1024: closed top bar shows only "Run", no More list; other tabs need a sideways scroll with no visible cue. The footer "…" covers History. B2. `O/explore/shots/70-closed-768.png`.
9. 1024x768: closed top bar shows "Run" and "More" only. B2. `O/explore/shots/70-closed-1024.png`.
10. German Parameters keeps "ERWEITERT: MESH". B1 and B2.
11. Keyboard shortcuts help (B2): readable, but face-selection entries stay half English ("Flächenauswahl bearbeiten: Invert, Grow, Delete…"). `O/explore/shots/61-shortcuts-de.png`.
12. File menu still lists "View with…" and "Edit with…" although the product declaration hides them. B2.

## Fixed in B2 (seen failing on B1)

Dropping photos on the 3D view (`E/🌐️World3dHost/👆️pointer-and-drop/🟠️catalogue-drag-enter/🟦️.ts` took every drop); parameter names squeezed to 1 px (now 87 px in a 300 px row, English and German); mode tabs covered by the menu bar at 1440 with a panel open.

## Passed

B1: start screen en/de; finished sample upright, fitted, orbit, Fit; OBJ, STL, PLY, 3MF, GLB of the sample; GLB round trip; photo picker; wrong-file notice; video import (52 frames); Remove photo; All photos sheet; face delete by click and rectangle with undo; undo during a delete preview keeps the model; simplify, smooth, fill holes; pause, resume, cancel; photo run with progress, automatic finish, verdict; all seven exports of the result with coloured PLY and LAS clouds; backup export and import; New document; Examples.
B2: layouts 1440, 1024, 390 in light and dark without covered controls (German dark at 1024); 3D-view drop; New document in place (3.4 s, no page reload); backup export.

## Not verified

Close dialog with the document name (it needs an unsaved document; blocking IndexedDB writes in the page did not produce one). Reload during and after a run. B2 was checked for shell behaviour only.

## Release candidate 4 (`:51804`, delivery folder served as `:51810`), 28 December

Verdict: do not release until blocker 1 is fixed.

### Blocker
1. A mesh edit after a reconstruction does nothing although the app says "Finalized" and "Saved in this browser". Sample photos, Fast, finish, Mesh editing, Simplify to 30000 (run reports 66169 to 30000), Finalize, export PLY: still 66169; a second attempt too; after a page reload still 66169. After that reload the same edit works (9999, kept over further reloads). The script saw the same after reopening through "Saved documents", for photo and video (`O/rc5-photo`, `O/rc5-video`, step `*-edit-after-reopen`). Edits of the small finished sample work.

### Should be fixed
2. German Analyze keeps "Stream", "Timestamp (ms)", "Asset" (`O/rc4/shots/analyze-de-DE.png`).
3. 12 MP import: the Frames window shows the picture zoomed and cropped (`O/rc5-big/shots/big-result.png`).

### Minor
- Saved documents collects empty documents, told apart only by date and time.
- Video photos in the COLMAP export are named `stream-…-frame-1.jpg`.
- The save-failure warning on "New document" names no document.

### Measured on `:51810` (machine load 12 to 20)
| Flow | Run | Model visible after reload | Through Saved documents |
|---|---|---|---|
| Video, 36 frames used, 99999 triangles | 120 s | 22.3, 22.0, 20.8 s | 25.7, 25.6 s |
| 24 sample photos, 66169 triangles | 104 s | 17.4 s (22 to 31 s on `:51804`) | 22.6, 23.3 s |
| 60 photos of 4000x3000 (259 MB) | 220 s, 51 of 60 used | 68.1 s (61.1 s before the run) | not run |

60 photos: import 60 s, "60 photos were reduced to at most 1600 px", saved, 87 MB browser storage, about 1.8 GB resident for all headless browser processes, main-thread heap up to 336 MB.
Reload during a run brings back the finished model (photo 21 s, video 21.7 s).

### Passed on `:51804`
Start screens, finished sample view, all sample exports including USDZ, shared unit and up-axis choice, imports and drops, video import, media include/exclude/remove, names, contact sheet, pause/resume/cancel, face delete and undo, undo during a delete preview (the model stays in the 3D view: 33865 solid pixels before, 33850 after, 12986 triangles), simplify, smooth, fill holes, crop (box not shrunk, effect not tested), measure, shortcuts help en/de, save-failure warning, File menu, backup, New document, Examples, all layouts 1440/1024/768/390 light and dark, reconstruction exports including COLMAP and USDZ (stored, 64-byte aligned, usda mesh and texture checked).

## Candidate 7 (`:51807`), 29 December

Steps 1 to 6 pass; no release blocker found in them. Runs `O/c7-photo`, `O/c7-bv`, `O/c7-video`, `O/c7-rest` (load 9 to 33).

| Case | Edits (PLY export equals the run's count) | After reload |
|---|---|---|
| Photo Fast, 66169 | 30000, smooth, delete to 22702, fill to 24427 | 24427 kept |
| Photo Balanced, 96234 | 30000, smooth, delete to 23592, fill to 25456 | 25456 kept, 36 s |
| Video, 99999 | 59999, 29999, smooth, delete to 26900, fill to 28755 | 28755 kept, 29.5 s |

Photo reopen: reload 43.1, 34.8, 32.8 s; Saved documents 51.9, 40.7 s; edit after reopening kept (12214, 34 s); reload during a run 34.1 s.
Crop with the box at 60 %: 12986 to 6865 triangles, extent 0.535 x 0.393 x 0.816 for a box of 0.508 x 0.373 x 0.802.
12 MP picture fitted in Frames; one Saved documents entry after three New document presses; video COLMAP names `orbit-0002.jpg`; German Analyze words translated.

Should fix: the video COLMAP `points3D.txt` has 6 of 1007 points further than 100 m, up to 1.4e8 m (dense cloud and mesh are unaffected).
Minor: in the Fast photo run the Results panel showed the previous triangle count right after each edit (correct after reload; no lag in Balanced and video).
Not repeated on candidate 7: the other flows last run on candidate 4.
The earlier video fixture under `release-1226` no longer exists; `live-journey/after-build/video/orbit.mp4` was used.

## Candidate 8 (`:51808`), 29 December

Verdict: install 8 (not worse than 7 anywhere measured); the 60-photo crash below is in both and needs a fix.
Runs `O/c8` (all flows, 129 of 131), `O/c8-again`, `O/c7-big`, `O/c8-big24`; comparisons `O/compare/*.png` (the engines orient the model differently, so headings differ except Balanced).

### Blocker, present in candidate 7 (installed) and 8
60 photos of 4000x3000 (the 24 sample views repeated, with noise) crash the engine at about 95 %: `turn.demand-exceeds-turn: original close demand exceeds the remaining Source grant` (release_bytes above maximum_release_bytes). Candidate 8: first run "No model could be created" with capture tips, second run "Plugin Recovery". Candidate 7: "Plugin Recovery". Candidate 4 built the same set (220 s, 51 of 60). 24 photos of 4000x3000 work on candidate 8 (156 s, reopened in 42.5 s).

### Minor (candidate 8)
- A set that cannot work ends cleanly ("No model could be created", no export) but gives only general capture tips, not the reason (8 copies: 12 s; 12 unrelated pictures: 37 s).
- Right after "Reconstruction finished" the view shows the point cloud for a moment before the mesh.
- Console repeats `remodeling-model-window-kind-required` (also in candidate 7, no visible effect).
- After Cancel the Media panel takes a moment to list the photos again.

### Comparison (load differs: 7 was measured at 15 to 33, 8 at 9 to 11, so times are not comparable)
| | Fast | Balanced | Video |
|---|---|---|---|
| run 7 / 8 (s) | 119 / 103 | 146 / 128 | 130 / 118 |
| triangles 7 / 8 | 66169 / 64945 | 96234 / 98482 | 99999 / 100000 |
| verdict 7 = 8 | good, 24/24, 0.2 px | good, 24/24, 0.2 px | weak parts, 36/36, 0.5 to 0.4 px |

COLMAP beyond 100 m on 8: none (photo furthest 1.49 m, video 1.81 m); video on 7 had 6.
Reload on 8: photo 20.5, 19.9, 18.3 s, Saved documents 26.9, 26.5 s; video 24, 24.2, 26.5 s; 60 photos (no model) 65.7 s.
Edit chains, exports, mesh tools, media, imports, layouts, documents, backup, crop, fitted 12 MP frame all pass.

## Candidates 10, 13, 14 and 15, 29 December

Verdict: install 15.

- 10 (`O/c10-long`): 60 photos at 12 MP three runs in one session (213, 219, 200 s), 60 of 60 used; Fast 117 s / 64945, Balanced 137 s / 98482, Detailed 189 s / 134199 triangles (browser memory peak 2.7 GB), video 118 s in the same session without reload. Found: a saved 60-photo result did not reopen (`backbone message exceeds its fixed byte cap`, 2 of 2); "could not be opened" flashed during reopening; unusable sets were called an internal limit.
- 13 (`O/c13-a`, `O/c13-b`): photo and video reload and Saved documents clean, no console errors, layouts 1440/1024/390, en/de start.
- 14 (`O/c14-big`): the failing 60-photo sequence passes: reopen 77.8 s after the run, 77.6 s after a mesh edit, 94.7 s after two more runs. Storage 92638371 B, backup 62448107 B before the previously failing reload.
- 15 (`O/c15`, `O/c15-b`): German start, photo run with reload and with edit and reload, GLB export, no console errors. Reasons shown first: 8 identical copies "Too few usable pictures: 1. At least 8 are needed, better 30."; 12 unrelated and the synthetic pure rotation "The pictures share too few details."

Open, minor: a pure rotation from one spot is not named as such (synthetic set of flat rectangles only; not tried with real photographs).
The 60-photo sequence was run on 14, not on 15.
