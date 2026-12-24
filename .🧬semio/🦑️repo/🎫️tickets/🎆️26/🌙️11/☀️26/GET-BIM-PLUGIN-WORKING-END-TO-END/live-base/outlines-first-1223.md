# Outline suite, to run first on the new framework (2026-12-23)

Patch: `outlines-first-1223.patch`. **Nothing was compiled.** The Rust passes `rustfmt` as a parse check. All results below come from a Python port of the framework geometry.

## Main finding

**Three walls of the shipped house vanish with the new framework, and they are already wrong today.** `w-g-north`, `w-u-south` and `w-u-north` have valid windows of unequal height. The new check (`ring_defect`) accepts them. The ear clipping then covers the wrong area, and the new version answers `stalled` with no triangles, for every layer.

| Wall | Right (m3) | Old framework | New framework |
| --- | --- | --- | --- |
| `w-g-north` | 9.19 | 13.21 | no mesh |
| `w-u-south` | 8.56 | 9.89 | no mesh |
| `w-u-north` | 8.21 | 12.05 | no mesh |

The two copies of the house in the fixtures (`ifc/🔥️energy`, `gbxml/🏠️house`) have the same three walls. No other ported outline is refused, in demo, office, or 95 snapshots less three (see Limits).

**Cause: a bug in the framework, in both versions**, `🔺️triangulation/🦀️.rs`, `bridge_hole` (line 235 in LIVE). The first hole is joined to the outline by a double edge. The next hole may hit that double edge from the wrong side, or join the wrong copy of its end point. No framework fixture has such a case. Among random rectangles with two separate rectangular holes 47 % fail, with four 81 %.

**Fix, tried in the port only:** 0 failures in 2,000 random plates each for 1, 2, 3, 4 and 8 holes (free and on a grid), all 18 framework fixtures unchanged, all three walls right.

1. Line 244: accept only rising edges, `a.y <= mp.y && mp.y <= b.y && a.y != b.y`.
2. Before `let v2` (line 271): among the ring nodes at the position of `bridge`, take the one whose corner sees `mp`. Convex corner: `mp` left of both edges. Reflex corner: left of one of them.

I recommend this fix before the trial build, or the house loses three walls.

## Run it

```
repo cargo --lang=en --store=shared --configuration=prototype --parallelism=1 -- test --locked -p semio-s-artifact-bim-model-incremental-tests -j 1 -- outlines
```

It sits in an existing test crate, so no manifest and no lock changes. That crate has the smallest closure of the test crates that reach the model graph (608 repository crates, 27 of them BIM). Its other test files must compile too. The suite does not name `refusal`; the BIM files it uses are equal in SEALED, LIVE and underlay2.

The patch applies on scratch copies of `~/.frz/bim`, `~/.frz/underlay2` and `~/.frz/live-1223`.

## What it covers

| Test | Checks | Predicted today |
| --- | --- | --- |
| `every_element_of_the_shipped_and_fixture_models_has_its_body` | 37 models, 856 elements of 12 kinds: mesh, finite coordinates, volume in range | red: the 3 walls, old and new |
| `no_outline_makes_its_element_vanish_without_a_trace` | 259 cases: right net volume, or a finding that names the element | red: 50 cases, old and new |
| `the_input_rules_refuse_the_outlines_the_solids_cannot_show` | which cases the input rules refuse | green |
| `a_section_and_an_envelope_keep_their_whole_area` | hatch of a section along a wall with two windows; ceiling of a hall under two rooms | hatch red on new only; ceiling red on both |

Each test lists all its problems at once. Components and MEP elements are not in the first test: their expected volume needs the formula evaluator. The outline cases do cover a family solid in a component.

Reference: `🧪️tests/🔷️outlines/🐍️.py` (`write`, `check`), own scanline area, audited by a matplotlib raster. It was run and writes the fixture. The volume ranges are tight for slabs, ceilings, straight roofs, columns and stairs. They are wide where joins or trims act: walls, beams, ramps, curtain walls and hosted railings.

## Cases, by what happens on the new version

**Vanish or lose a part, nothing reported (50):**

| Outline | Kinds | Answer | Refused at input? |
| --- | --- | --- | --- |
| two or three unequal holes | slab, ceiling | stalled | **no, valid** |
| two or three unequal windows, also with a door or in an arc wall | wall | stalled | **no, valid** |
| windows that share a jamb, stand 1e-10 to 1e-6 m apart, or are stacked | wall | stalled | **no, valid** |
| spike outward | column, beam, railing, wall sweep | stalled | **no** |
| figure of eight | wall sweep, curtain mullion | self-intersecting | **no** |
| figure of eight | column, beam, railing | self-intersecting | yes |
| hole across the edge, outside, or over everything | slab, ceiling | hole outside | yes |
| hole in the corner, touching the corner, equal to the outline | slab, ceiling | stalled | yes |
| overlapping holes, hole in a hole | slab, ceiling | overlapping holes | yes |
| the same hole twice | slab, ceiling | stalled | yes |

The old version gives most of these a wrong volume instead, also unreported.

"Refused at input" means the mutations (`horizontal_rules`, `profile_problem`). **IFC import and opening a file do not pass these rules.** The import writes slabs and ceilings straight into the model (`🚪️io/📥️import/🏗️ifc/🏗️elements` line 82, `🔲️ceilings` line 68).

**Vanish, but reported:** figure of eight and outward spike of slab, ceiling and roof; a hole that crosses itself.

**Right:** doubled point, clockwise, inward spike, outline pinched to a point, slits of 1e-10 to 1e-6 m, hole on the edge, holes that share an edge, holes 1e-10 to 1e-6 m from the edge or apart, concave L, T and U roofs, spiral winders to the centre. Some of them also get a finding, for example a doubled point in a slab ("crosses itself"). A winder with a zero-width wedge has no body and is reported as too shallow. Overlapping or nested windows, and windows on the wall end or at the top, are reported and not cut. A crossing polygon in a family is reported.

## Smallest right fix in BIM

With the framework fix 36 of the 50 stay red. Not done, not tested:

1. **Clean outline and holes with the region boolean BIM already uses** (`region_boolean`, difference of outline and holes), one helper in `🧊️element-solids/📐️plan-kit`, one prism per resulting region. Callers: `⬜️slabs` line 39, `🔲️ceilings` line 43, flat and shed roofs `🏠️roofs` line 220. This should cure the hole cases (holes across the edge, in the corner, overlapping, nested, doubled, outside). To check: how the boolean treats gaps below its epsilon.
2. **Unite touching cuts of a wall** before `face` (`🧱️walls` line 191), for stacked windows.
3. **Report what has no body.** `⚠️diagnostics/📐️validity`: `outline` (line 43) looks at each loop alone, so it never sees a hole against its boundary. Add that, and `profile_problem` for the profiles of columns, beams, railings, sweeps and mullions.
4. **Close the input gap:** `profile_flaw` (`🦉️wall-geometry` line 175) should call `profile_problem`, and `outline_problem` should refuse an edge that doubles back.
5. **Safety net:** a finding for every element with a type and layers whose solid is empty. Roofs already carry such a reason in `SolidEntry.fallback`.

## Other places that ignore `refusal`

- `🌡️energy-envelope` line 644: a floor or ceiling part with holes loses its surface, so its heat loss is missing. The fourth test covers it.
- `🖼️view-linework/🏛️vertical` line 39: the cut stays drawn, but no longer hides what lies behind it. Not tested.
- `🧱️wall-layout/🔗️joins` line 305 and `🖌️render/🌡️envelope` line 164: single rings without holes. I found no way to a refusal from valid data. Not tested.

## How far the port can be trusted

It reproduces all 28 framework fixture cases (10 old, 11 new, 7 refusals) and all 112 committed oracle volumes it was compared with. The wrong bridge can also be followed by hand in the Rust source.

**Limits.** Not ported: curtain wall panels, window and door fillers, ramps, hosted railings, components as placed, MEP (all boxes or ring sweeps), the region boolean, and the rooms of the shipped models, so whether a real energy surface is lost is unknown. Three snapshots were skipped: two synthetic SQLite fixtures and the schema file. The mutation fixtures (3,190 more snapshots) hold no further refusal. Whether two windows fail can depend on the last bit of a coordinate, so a similar wall may pass.

Scripts: `~/.frz/tri/port` (`kernel.py`, `model.py`, `scan.py`, `dry.py`, `fix.py`), `~/.frz/tri/gen.sh`, `~/.frz/tri/patch.py`.
