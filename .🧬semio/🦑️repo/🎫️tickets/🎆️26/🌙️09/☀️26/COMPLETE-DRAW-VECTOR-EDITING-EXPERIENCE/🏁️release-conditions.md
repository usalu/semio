# 🏁️ Release conditions for the first real version of Draw

The gate for the third build. Every condition is judged as a person would see it: nothing is lost, nothing fails silently, every refusal is a sentence in the person's language. EN and DE, desktop first.

## How to run

`K` = this ticket's `🚶️walk-kit`, `U` = address of the served release folder, `R` = the source tree it was built from.

```
export ORIGIN=U SEMIO_RELEASE_SOURCE=R
"$K/run-direct.sh" <name> <journey-ids,comma> --locale en            # a journey row of ✅️acceptance.md
"$K/run-direct.sh" <name> probe --probe "$K/probes/<p>.mjs" --locale en --out <folder>   # a probe
```

One browser at a time, on a quiet machine. Long probes need `PROBE_BUDGET=<ms> DEADLINE=<s>`.

## Fixed case: act at once

`zsh 🚶️walk-kit/atonce.sh` (ORIGIN, SEMIO_RELEASE_SOURCE): a blank drawing, no settle time, the rectangle tool by key `R` 8 times and by click 8 times, judged in the export. Must be 16 of 16. e11, 27.12. 18:50: key 0 of 8 (lost without a word), click 8 of 8; key after 8 s 4 of 4.

## Before the trial snapshot and before a cut

`python3 -I -B check-applied.py` in the ticket folder: no `LOST` edit, and every `REWRITTEN` one of the recent lists read. A sync has dropped applied edits without a word.

## Gate 1: half an hour of drawing

Run: `WALK_SW=block TARGETS=100,250,500 MOVES=400,800 PROBE_BUDGET=5400000 DEADLINE=5500 … probe --probe "$K/probes/strokes.mjs" --bare`

| condition | must | measured 27 Dec, preview e5 |
|---|---|---|
| every stroke is there at 100, 250, 500 | 0 lost | **21 of 30** (400 moves), **40 of 60** (400 and 800 moves); strokes vanish without a word. Sent in bursts: 8 of 60 |
| the program still runs at 500 | no stop | not reached; 255 → 344 MiB at 30 strokes, 421 MiB at 60, of 512 MiB; console warns past 60 % |
| memory level | flat at rest, and room left at 500 | flat after 60 s; about 3 MiB per stroke, so an end near stroke 80 (extrapolated) |
| reload after each block | opens, same strokes, under 5 s | 40 strokes reopen as 40; 8 paths ready after 1.7–2.1 s; 250 and 500 never reached |
| stored size opens again | any size a person can draw | 23 KB at 8 paths reopens; with pictures, above 130–200 KB is refused; nothing larger tried |

Paths arrive with 19–31 segments for 400–800 pointer moves.

## Gate 2: large single things

| condition | must | measured |
|---|---|---|
| one stroke of 2,000 moves | drawn, or refused in words | not walked in the browser; bench: a 400-point wiggly path is 141 cubics, the first press beside it took 9.6 s (pencil and select), +50 MiB |
| one step changing many things (group, delete, paste of 1,000) | stored, or refused before it happens | a step with more than 128 operations is never stored (panel); ungroup of 1,000 shapes about 40 s |
| 1,000 and 10,000 layers: open, drag, zoom | usable, `speed.sh` budgets | `speed.sh` never run |
| groups 65 deep | drawn or refused in words | e4: the import changed nothing and said nothing (`imports.mjs WAY=nested`; my test file is unverified) |
| number of changes a drawing takes | no limit a person meets | preview notice: about 7,700 |

## Gate 3: pictures

| condition | must | measured |
|---|---|---|
| paste, drop, menu, SVG and JSON with a photo of 2–5 MB | inserted, survives reload | e5 refuses every picture ("Pictures cannot be inserted in this preview.") |
| small pictures | same | e4: PNG up to 23 KB and JPEG up to 9 KB fine; PNG 47 KB and JPEG 17 KB did not reopen; JPEG 37 KB stopped the program |

## Gate 4: files

| condition | must | measured |
|---|---|---|
| save as `.semio`, open it again | identical drawing | e4: not walked (`imports.mjs WAY=open`, repaired, not run) |
| SVG, JSON import of what Draw exported | any size | exports above 47.9 KB cannot be imported again (said on export) |
| DXF, PDF import | shapes arrive, drawing answers afterwards | e4: both fine (group with paths, 7–8 s) |
| PNG, SVG, PDF export | right pixels and shapes | pass on earlier cuts; e builds not walked |
| a drawing from the preview | opens, or refused in words and kept | journeys `preview-leftovers-make`, `preview-drawings-open-or-are-refused`: never completed |

## Gate 5: text and typing

| condition | must | measured |
|---|---|---|
| type at once after clicking with Text | every letter in the text | e4 lost the first letter below about 1 s; e5 cured in the builder's series (EN 49 of 50, DE 50 of 50), not re-measured by this walk |
| the text editor opens after drawing strokes | within 1 s | e5: did not open within 30 s, 2–3 times (`halfhour.mjs`) |
| F2, number, name fields, tool keys, Escape | every key lands where meant | e4: fine (`typing.mjs`) |
| weight bold | works | not in this version (fonts await the user's decision) |

## Gate 6: panels, layers, tools

| condition | must | measured |
|---|---|---|
| no panel covers where a person draws | or it moves away | the Command panel covers the lower middle of the canvas |
| group, then ungroup at once | works | e4: Cmd+Shift+G refused, the children stay selected |
| the chosen tool stays for the next stroke, or says it does not | a person's next drag draws | "Keep Tool Active" is off: after a stroke the tool is Select |
| layer list: reorder by name and grip, rename, eye, lock | works | reorder and F2 fine on E; no eye and lock buttons |
| close a window, open a panel | never stops the program | E stopped; the close button is gone since |

## Gate 7: opening, switching, reloading

| condition | must | measured |
|---|---|---|
| Blank Drawing right after start, 30 starts | 30 open | 30 of 30 on E |
| act at once after a drawing opens | nothing dropped | e4: 8 of 8 (`newdoc.mjs`, `WALK_SETTLE_MS=0`); E: 3 of 8 |
| change fill type, then press or drag | answers | e4: 6 of 6 (`resize-handle.mjs`); E: wedged 6 of 6 |
| New document after exports | starts | e4: fine |
| export right after switching drawings | delivered, or a sentence | e5/e4: refused "document-switching" with no sentence, seen twice in free use |

## Gate 8: everything else a person uses

The whole of `✅️acceptance.md` (171 rows), EN then DE, every row passing, on the release folder itself; then 20 minutes of free use (`free.mjs`). Measured: no release has had a complete round. On e4 12 journeys ran before the page was replaced; This walk has not run German on any E build.

## Fixed case: thick after long

One wavy pencil stroke of 20 s at 60 samples a second (about 100 curve pieces), then stroke width 24 in the inspector. Run three times:
`SECONDS_DRAWN=20 THICK=1 NOUNDO=1 … --journey probe --probe 🚶️walk-kit/probes/outline.mjs`

| condition | must | measured on e11 (27.12., 18:28–18:39) |
|---|---|---|
| the thick stroke is painted | within 2 s | 0 of 3 within 6 s; once late (after "Working…"), twice not seen |
| a shape drawn next is painted | 3 of 3 | 0 of 3 (once not taken, twice in the document and not drawn); notice "limit of this preview" |
| an older shape can be selected after the width change | 1 selected | not measured |
| reload with the thick stroke in the document | all layers back and painted | not measured (with the thin 60 s stroke: fine) |

## Not yet measured at all

Speed (`speed.sh`, quiet machine), 1024 px width, phone and tablet, screen reader, text on a path (`textpath.mjs`), two tabs on a release folder, offline after the first visit, "previous copy".
