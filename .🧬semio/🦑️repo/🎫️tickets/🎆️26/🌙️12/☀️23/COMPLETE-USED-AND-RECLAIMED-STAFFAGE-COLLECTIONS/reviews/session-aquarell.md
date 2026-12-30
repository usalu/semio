# Session aquarell: ledger

- Rules in force (standard way for all later assets, parent session, 24 Dec): the lean way. One fresh Fable medium agent per asset, one after the other, about 25 tool calls; it reads only `styles-brief.md` (sections Work, Tools, Done), `style-notes-aquarell.md`, the section "For the style modellers" of the asset's report, the rig, and the first 60 lines of `example-skeleton.py`. All four scales are written before the first render, one own round of corrections, publish, full review, one pose, one clip. At most one round back, small corrections by the coordinator. If Fable refuses: stop and note where.
- `style-notes-aquarell.md` is finished and replaces the canon for the modellers. Its skeleton ran at 1:200 only (validators ok, its painted sheet was not looked at); the first asset is the real proof and is reviewed before the second batch starts.
- Finding: of the published aquarell sheets, only the canon ones (cafe-chair, street-lamp, city-car) meet the scale rules according to the notes agent; published used/reclaimed siblings clog at 1:200 and 1:500. Not corrected here, outside this task.
- Tools: `🧰️aquarell/review.py` (checks, 2D and 3D sheets), `🧰️aquarell/ready.py` (published and not handed out), `🧰️aquarell/handed.txt` (handed out).
- Preview: since 23:29 the shared `styled-model-preview.ts` draws the 3D views through the product pipeline (parent session), outlines of 0.1 mm included; the canon has the same. It also handles realistic drawings with `body` shapes; no preload is needed any more.
- Second look in the corrected 3D view (24 Dec): washbasin, roof window, plate exchanger at 1:100, 1:200, 1:500 and the fence at all scales: no defects, nothing sent back.
- Polish list (after all assets are drawn, if Fable allows): 3D foliage of used-pergola and used-raised-garden-bed; lugs shining through the upright bathtub in plan; a real hollow for the tray of used-wheelbarrow in 3D.
- STOP (parent session, 24 Dec): after used-recorder-set and reclaimed-balcony-railing start nothing new until the parent writes again.

| # | slug | agent | checks | sheets looked at | registered | remarks |
|---|---|---|---|---|---|---|
| 14 | reclaimed-washbasin | washbasin author, role fix by coordinator | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted after one round; the 1:50 drawing has 48 to 52 shapes per view, above the 45 of the notes |
| 2 | reclaimed-roof-window | pair 2 | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted without changes |
| 27 | used-picket-playground-fence | pair 1 | styles 0, volumes 0 (author, after the fix) | 2D and 3D, all scales | yes | one round (3D shade on footings); shape budget exceeded on purpose, the pickets are the object |
| 69 | used-gasketed-plate-exchanger | pair 1 | styles 0, volumes 0 (author, after the fix) | 2D and 3D, all scales | yes | one round (3D shade was an ellipse); pack nearly vanishes in pose `opened` at 1:200 and 1:500 |
| 10 | reclaimed-facade-element | pair 2 | styles 0, volumes 0 (author, after the fix) | 2D and 3D, all scales, pose `lifted` | yes | accepted after one round (glass, rail); at 1:500 the slab is paper in 2D and grey in 3D |
| 22 | used-kids-bicycle | pair 3 | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted without changes; tyre rings slightly polygonal |
| 36 | used-french-horn | pair 3 | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted after one round (case wash, bell); 1:50 and 1:100 stay above the shape budget; horn small in the side elevation |
| 29 | used-park-pavilion | pair 4 | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted without changes, best sheet so far |
| 24 | used-ebike-charging-pillar | pair 4 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; door touches slightly angular |
| 21 | used-rocking-horse | pair 5 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `rocking` | yes | accepted without changes; 3D outline heavy at 1:500 |
| 26 | used-chain-post-fence | pair 5 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `chain-swinging` | yes | accepted without changes; shape budget exceeded, each of the 39 chain bones needs its own stroke; 3D outline greys the chains at 1:200 and 1:500 |
| 12 | reclaimed-raised-floor-panels | pair 6 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; same fin-shaped shade at all scales; straps `sap-green` |
| 31 | used-compost-bins | pair 6 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; heaps flat in plan |
| 28 | used-pergola | pair 7 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `rafter-lift-out` | yes | accepted; polish: rose on the post in 3D stacked like beads |
| 30 | used-raised-garden-bed | pair 7 | styles 0, volumes 0 (author) | 2D and 3D, all scales, pose and clip `maintenance` | yes | accepted; polish: tall plants in 3D are two smooth balls |
| 6 | reclaimed-steel-window | trio 1 | styles 0, volumes 0 (author, after the fix) | 2D and 3D, all scales | yes | accepted after one round (vent at 1:500 is glass) |
| 15 | reclaimed-cast-iron-bathtub | trio 1 | styles 0, volumes 0 (author, after the fix) | 2D and 3D, all scales, pose `reinstalled` | yes | accepted after one round (round rim). OPEN: look at the plan of `reinstalled` again when the engine is fixed |
| 8 | reclaimed-fire-door | trio 1 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; opened leaf bare in the front view |
| 11 | reclaimed-stone-cladding-slabs | trio 2 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `lift` | yes | accepted without changes |
| 19 | used-ironing-board | trio 2 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `unfold` | yes | accepted without changes; touches slightly angular |
| 49 | used-pa-system | trio 2 | styles 0, volumes 0 (author) | 2D and 3D, all scales, clip `stands-extend` | yes | accepted without changes; tripods heavier than the cabinets at 1:500 |
| 72 | used-control-cabinet | trio 3 | styles 0, volumes 0 (author) | 2D and 3D, all scales, pose `reinstalled-open` | yes | accepted without changes; document pocket behind the opened leaf in the front view (paint order, look again after the engine fix) |
| 47 | used-zither | trio 3 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; strings heavy in plan |
| 43 | used-recorder-set | trio 3 | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; 3D outline heavy at 1:500 |
| 18 | reclaimed-balcony-railing | single | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted without changes; scrolls kept at 1:500 as the sign of the object |
| 61 | used-splitter-silencer | single | styles 0, volumes 0 | 2D and 3D, all scales, pose `splitter-pulled` | yes | accepted without changes; neutral touch a hard wedge in 3D, casing one flat tone in 3D |
| 33 | used-wheelbarrow | lean | styles 0, volumes 0 (author) | 2D and 3D, all scales | yes | accepted without changes; polish: the tray in 3D is closed, the hollow only a dark touch |
| 3 | reclaimed-zinc-gutter-bundle | lean | styles 0, volumes 0 | 2D and 3D, all scales | yes | accepted; coordinator set the missing `K` corners of brackets and gutter at 1:200 and 1:500 (elevation 1:500 from 5.4 to 0.2 %); end view crowded at 1:50 |

## State at the stop (24 Dec, 28 of 75)

- All 28 drawn assets are accepted; common run over them: styles problems 0 (28 renditions, 112 scales, 28 manifest rows), volumes all valid. No agent is running.
- Open: 47 assets not drawn, first of them used-music-stands-and-chairs. Both poses that waited for the engine fix were looked at again: cabinet pocket right; bathtub shows its inside, the lugs still shine faintly through the translucent washes (polish). Polish list above.
- To go on: `python3 🧰️aquarell/ready.py` (what is ready), `python3 🧰️aquarell/changed.py` (realistic documents changed since the review).
- 24 Dec: the parent session appended provenance notes to 23 realistic documents (no geometry, by its note in `requests.md`); all 26 checked again without problems, stored as reviewed.
- 24 Dec: resumed in the lean way for used-wheelbarrow, reclaimed-zinc-gutter-bundle, used-music-stands-and-chairs, in this order; then pause.
- 24 Dec: Fable refused (weekly limit, reset 30 Dec 22:00) while the agent of used-music-stands-and-chairs was reading. Nothing of the asset exists in aquarell: no script, no rendition file, no manifest entry. Start it with a fresh agent in the lean way (`ready.py` lists it). PAUSED until the parent session writes again.
