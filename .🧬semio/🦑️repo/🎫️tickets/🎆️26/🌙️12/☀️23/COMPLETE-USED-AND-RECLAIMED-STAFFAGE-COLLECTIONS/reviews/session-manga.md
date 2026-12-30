# Session manga: Ledger

Coordinator of the `manga` renditions for all 75 rows of `K/assign.json`. States: waiting (realistic not published), drawing (agent), review (sheets with the coordinator), done.

| batch | assets | agent | state |
|---|---|---|---|
| 0 | `style-notes-manga.md` and runner for `K/🧰️manga` sheets | canon study | done |
| 1 | reclaimed-washbasin, used-picket-playground-fence | Fable | done: all sheets looked at, checks clean |
| 2 | used-gasketed-plate-exchanger, reclaimed-roof-window | Fable | done: all sheets looked at, checks clean |
| 3 | reclaimed-facade-element, used-french-horn | Fable | done: all sheets looked at, checks clean |
| 4 | used-kids-bicycle, used-park-pavilion | Fable | done: all sheets looked at, checks clean |
| 5 | used-ebike-charging-pillar, used-rocking-horse | Fable | done: all sheets looked at, checks clean |
| 6 | used-chain-post-fence, reclaimed-raised-floor-panels | Fable | done: all sheets looked at, checks clean |
| 7 | used-compost-bins, used-pergola | Fable | done: all sheets looked at, checks clean |
| 8 | used-raised-garden-bed, reclaimed-steel-window, reclaimed-cast-iron-bathtub | Fable | done: all sheets looked at, checks clean |
| 9 | reclaimed-fire-door, reclaimed-stone-cladding-slabs, used-ironing-board | Fable | done: all sheets looked at, checks clean |
| 10 | used-pa-system, used-control-cabinet, used-zither | Fable | done: all sheets looked at, checks clean |
| 11 | used-recorder-set, reclaimed-balcony-railing | Fable | done: all sheets looked at, checks clean |
| 12 | used-splitter-silencer | Fable | done: all sheets looked at, checks clean |
| 13 | used-wheelbarrow | Fable | done: all sheets looked at, checks clean |
| 14 | reclaimed-zinc-gutter-bundle | Fable | done: all sheets looked at, checks clean |
| 15 | used-music-stands-and-chairs | Fable | done: published and registered, checks clean; 1:500 corrected (white seat, back and desk masses with one outline each, 48 solids), rest, `played` and inked sheet looked at |

Pace (dev: "Slow down", relayed by the parent session): at most one agent at a time; the next batch starts only when the previous agent has finished.

Update from the parent session: two agents at a time, two or three assets each. Order after batch 2: reclaimed-facade-element, used-french-horn, used-kids-bicycle, used-park-pavilion, used-ebike-charging-pillar, used-rocking-horse, used-chain-post-fence, reclaimed-raised-floor-panels, used-compost-bins, then by publication. On hold until their plants are remodelled: used-pergola, used-raised-garden-bed.

Update from the parent session: the hold on used-pergola and used-raised-garden-bed is lifted. Order after used-compost-bins: used-pergola, used-raised-garden-bed, reclaimed-steel-window, reclaimed-cast-iron-bathtub, reclaimed-fire-door, reclaimed-stone-cladding-slabs, used-ironing-board, then by publication.

Update from the parent session (2026-12-24): order after batches 7 and 8: reclaimed-fire-door, reclaimed-stone-cladding-slabs, used-ironing-board, used-pa-system, used-control-cabinet, used-zither, used-recorder-set, reclaimed-balcony-railing. Later: reclaimed-zinc-gutter-bundle, used-splitter-silencer, used-wheelbarrow, used-music-stands-and-chairs. Two agents. Send back only defects a viewer would notice. The shared preview tool works on assets with plants again.

## State (2026-12-24, Fable limit reached)

28 of 75 accepted. No agent is running; paused until the parent session writes. Fable resets on 2026-12-30 at 22:00.

**Update 2026-12-24 05:50: used-music-stands-and-chairs is published, registered and accepted (29 of 75); its 1:500, the open tray of used-wheelbarrow (1:50 to 1:200) and the 1:200 straps of reclaimed-raised-floor-panels were corrected, see `reports/styles-manga.md`. The paragraph below is the state before that.**

**Where it stopped: used-music-stands-and-chairs.** Not published, not registered, no report section, no review sheets. On disk: the sheet `🧰️manga/used-music-stands-and-chairs.py` with parts for all four scales, its draft `🗑️generated/manga/used-music-stands-and-chairs.json` and previews of single scales in `🗑️generated/manga/manga/` (keep them until the asset is done). The sheet was edited last at 02:38:53 and its draft written at 02:38:55; the 1:500 contact sheet is older (02:37:57), so the last change has not been looked at.
Next step: resume the same agent if this session still has it, otherwise give a fresh Fable agent the sheet as its starting point; look at all four scales, correct, publish, checks, ten review sheets, report section, delete drafts.

The other 46 rows had no published realistic asset when last checked.
Weakest accepted views: used-zither side views from 1:100 (nearly black), used-recorder-set at 1:500 (a black stair of blocks), used-raised-garden-bed plan at 1:200, reclaimed-zinc-gutter-bundle 3D at 1:500 (nearly black).

## Standard way for all later assets (parent session, 2026-12-24)

One fresh Fable medium agent per asset, one after the other. It reads only `style-notes-manga.md` (not the canon), the asset's report section, `--facts`, the realistic drawings and body, and at most one pattern sheet; few planned drafts, few tool calls. One correction round at most; small corrections by the coordinator. If Fable refuses, stop and note here where.
Running order now: used-wheelbarrow, reclaimed-zinc-gutter-bundle, used-music-stands-and-chairs; then pause until the parent session writes.
