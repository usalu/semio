# 🔮️ Python references and ground notices (2026-12-23)

Copy `~/.frz/features1223-r1`. **Nothing compiled, no Rust test run, no git.** `rustfmt` parses the edited Rust files.

## How the references were run

`/Users/ueli/Documents/semio/.venv/bin/python3 -I -B`, all 91 `.py` files under `✏️s/🔌️plugins/🏙️bim`, through `references-1223-guard.py` (blocks writes; appends the repo's cached workspace `site-packages` for shapely, ifcopenshell, lxml, jsonschema, sympy, which the venv lacks, and the test host folder). Standalone harness references take `check <fixtures root>`. References that need the framework or the energy plugin (absent from the copy) ran from a throwaway clone with those from the live tree.

The guard blocks `open`, not `unlink`: running the `write` mode of `📦️infer-bim-1-solids-rest` deleted nine `🧊️element-solids` fixtures. They were restored from a clone made before, and the reference's `check` passes on them.

## Previously skipped or partial

- `🔷️outlines/🐍️.py`: passes (37 models, 858 bodies, 384 outlines).
- Terrain SciPy comparison: ran, agrees. `--check` failed for another reason (below).
- Sun, calculated columns, IFC colour styles: pass.

## Failures and fixes (paths below `✳️any`)

| Reference | Cause | Fixed in |
| --- | --- | --- |
| terrain | `sum()` of floats differs between Python versions | reference uses `math.fsum`; fixture rewritten |
| foundations | Shapely `buffer` simplifies a finely sampled arc, so the cap tilts; the fixture's `-2.4e-05` bound was wrong too | reference bounds the band between its two offset sides; fixture now `0.0` |
| solids-rest, roofs | `py_straight_skeleton` rounds node times to 1e-6 | reference returns the exact linear program on convex polygons, tolerance 1e-6 |
| sheets-svg, sheets-pdf | iterated the new `✂️dxf-viewport` folder, which has no export | references skip folders without their export |
| views | read `view["hidden"]`, which no longer exists | reference reads `category_overrides` |
| mutate-model (`set-annotation-style/restates-an-unchanged-field`) | after-snapshot had `gap` 2, mutation and diff say 0.2 | **fixture** `➡️after` |

## Still failing

`✏️editor/🧵️gestures/🧪️tests/⏱️latency/🐍️.py`: 25 armed tools have no scripted interaction in `🧫️fixtures/🔣️.json` (`break-line`, `building-pad`, `calibrate-underlay`, `callout`, `corner`, `detail-component`, `detail-line`, `detail-region`, `dimension-angle`, `dimension-diameter`, `dimension-radius`, `draw-elevation`, `draw-section`, `fillet`, `foundation`, `insulation`, `match`, `move-underlay`, `paste`, `revision-cloud`, `scope-box`, `spot-coordinate`, `spot-elevation`, `spot-slope`, `terrain-point`). Not written: each needs anchors, model content and an edit count that only the Rust runner can confirm.

Not standalone by design (not failures): the helper modules under `🏗️export-bim-1-ifc/*/` run through the main IFC reference.

## Ground notices

New diagnostic codes, English and German, replacing the generic `body.missing` for terrain and pad stand-ins:

| Code | When |
| --- | --- |
| `terrain.points` | fewer than three usable points, or all on one line |
| `terrain.boundary` | boundary not a simple polygon |
| `terrain.interval` | contour interval not above zero |
| `terrain.unplaced` (warning) | terrain or pad on a site without building or storey |
| `pad.level`, `pad.batter`, `pad.outline` | why a pad is not cut; `outline` includes self-crossing |
| `reference.pad-terrain` | pad names a missing terrain |

`pad_cuts` now rests on `pad_refusal`, which triangulates (`ring_defect`), so an outline that crosses itself gets a stand-in; before, it was reported nowhere. Changed: diagnostics (codes, `READS`, storey dependency), messages, validity, references (`ReferenceView.terrain_sites`, `pad_terrains`), `🫧️stand-ins`, TypeScript unions, inference schema enum.

Tests: fixture `🧪️tests/🧫️fixtures/💡️inferences/⛰️ground-notices` (14 cases), reference `🧪️tests/⛰️ground-notices/🐍️.py` (numpy; passes), Rust test `a_ground_that_cannot_be_shown_says_why_in_both_languages` in the outlines test (not run).
