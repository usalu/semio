# Model graph dependency audit (`~/.frz/ccx`, by reading only; nothing run)

Paths are under `…/✳️any/🧬️schema/💡️inferences/`. MG = `🕸️model-graph`.

## Totals and `spaces.contains_key` (MG/🧮️compute 697): cannot go stale today
It can only flip for id `x` if `Quantity(x)` changes its `dep_input` (the space arm, `🧮️quantities` 731-732, encodes unlike every other arm) or leaves/enters Totals' parent list; Totals chains parent hashes.
So replacement under one key, space add/remove, import, undo and cache hits all recompute it or serve a value of equal spaceness. Assumes ids unique across collections.

`touched == false` and no parent moved means carried: `dep_input` is never evaluated, the node never recomputed (framework `💡️inference/🔄️field-update` 56-72). Exceptions: no link, parent list changed, value missing, link older than the kept periods (8), cache off.
A parent "moved" when its hash was committed. The early cutoff breaks the argument: `None == None` across space → bodiless slab would cut and leave `missing` stale.

## Gaps that show a wrong value today (incremental or cached differs from cold)
| # | gap | edit |
|---|---|---|
| S1 | MG/🦀️ 235-241 `READS` lacks `spots, details, scope_boxes, revision_clouds, view_filters, filter_overrides, element_overrides, line_styles, object_styles, view_templates` (the leaf `READS` of plan/view/sheet list them). The gate (MG/📡️session 512; framework `🗄️cache-and-session` 266) skips the whole run | create a spot or a revision cloud, set an element override: Plan/View/Sheet unchanged until another edit. Path: `begin_sync_at` (session 527-547, background step 440). The funded `begin_full` path (557-567) is not gated |
| S2 | MG/🎯️dirty 159: `Sheet` touched lacks `revision_clouds` (its dep has it) | cloud on a sheet: stays stale in the sync path even after other edits, until a sheet, viewport, view or schedule row changes |
| S3 | `🧮️quantities` 723-724: railing densities = `railing.material` only; `solid_rows` (270, 664) also reads the glass infill material | change the glass material's density: `Quantity(railing)` mass, Totals, schedules stale (touched is true, hash equal; a warm cache serves it too) |
| S4 | `🪧️annotation-layout` 301-329 `element_input` lacks `curtain_wall_types` (also ceiling types, ceilings, ramps, components, mep) | rename a curtain wall type that a Type tag reads: `Annotation(storey)`, so the Plan and plan views, keep the old text |
| S5 | `🏷️effective-properties` 357 `findings_dependency` = classifications + systems; `findings` (323) also reads holder existence and storey | move a wall with an unknown classification code to another storey (no property templates/values): `Diagnostics(Data)` keeps the old storey |
| S6 | `🖌️graphics` 196: `graphics::dependency` omits `wall_sweeps` | element override or view filter hiding/restyling a wall sweep: the View keeps it, also after later edits |
| S7 (narrow) | `⚠️diagnostics` 352-383 `storey_dependency` lacks material existence (`🔗️references` 75) and profile-family existence for sweeps | create the material a ramp dangles on (dangling only via import; delete refuses used ones): the storey finding stays |

## Undeclared reads that are wrong cold as well (not staleness)
- C1 `Quantity(curtain wall)` has no `Family` parent (MG/🧭️plan 337-341) but `takeoff` resolves mullion profiles (compute 624): a family mullion gives empty panel and mullion takeoff.
- C2 `Solid(WallSweep)` gets no family profiles (`🧷️wall-sweeps` 42): a family-profile sweep has no body. The curtain `Host` (compute 437) and room obstacles (`🏠️spaces` 130) read a family mullion depth unresolved.
- C3 unverified: beam joiners' column family profile (beam parents hold the beam's family only); a view-hosted spot in a plan view (plan.rs 322 declares solids of storey-hosted spots only).

## All 38 node kinds
"T" = `touched` is always true. "snap" = snapshot rows in `dep_input`.

| node | compute reads | declares | gap | wrong today |
|---|---|---|---|---|
| Storey | storey, building, site elevation; storey below | same; own/building/site rows | - | no |
| Band | wall axis, location, joins, layers | same; row/type | - | no |
| Cut | opening, window/door type | same; row/type | - | no |
| WallLayout | wall, layers; levels, bands, surfaces; `edges()` of other walls (cycle) | wall+layers; Storey, Band, Surface; row/type | attach `apply` 383 reads other walls' targets; only an invalid wall-to-wall attach | no (reachable edits) |
| CurtainLayout | curtain, type grids/panel, overrides; levels | same; row/type/overrides | - | no |
| Host | wall or curtain, placement, mullion; level, layout | placement, axis, mullion; parents | C2 (family mullion) | cold only |
| OpeningFrame | opening, type; host, own and sibling cuts | same; row/type | - | no |
| StairRun / RampRun | stair/ramp; levels | row; own row | - | no |
| Surface | slab/ceiling/roof + type; level, region | same; row/type | - | no |
| Region | outline, holes, overhang | same; row/type | - | no |
| Solid | per family: element + type, columns (beam), rail host, pad, foundation; stand-ins | `solid_dependency`; storeys, layouts, frames, runs, family parents; per-family collections | C2 sweep family profile | cold only |
| Room | spaces, curtain bands, columns, slabs above, ceilings; layouts | same; Storey, layouts, regions; T | family mullion depth unresolved | cold only |
| Plan | storey records and types, grids, spaces, terrain/pads, drafting (spots, details, boxes, clouds) | same + hatches; parents; T | S1; stale Annotation parent S4 | yes |
| Annotation | hosted rows, styles, anchored/tagged elements, language | `hosted_dependency`; face layouts; T | S4 | yes |
| View | plan dep, views, markers, drafting, graphics, scales | `view_linework::dependency`; T | S1, S6 | yes |
| Sheet | sheet, viewports, views (kind, name), schedules, clouds, underlays, units, language | same; View, Schedule; selective | S1, S2 | yes |
| Quantity | element, type, densities; hosted openings, frames, solid, runs, levels, family, room, regions | `quantities::dependency`; parents; element/host/rail host/materials/space | S3; C1 | yes |
| Totals | parents; `spaces.contains_key` | parent list; touched false | implicit, covered by Quantity | no |
| Schedule | schedule, authored facts, language; quantities, properties | same; T | - (inherits S3) | via S3 |
| Zone | zone density, member ids; quantities | same; T | - | no |
| Scheme | scheme rule, space usage/zone, densities | same; T | - | no |
| PhaseVisibility | elements and phases of storey | the value itself; T | - | no |
| OptionScope | options, worksets, memberships, ids, hosts | same; T | - | no |
| Properties | own values, templates, type, target; type's values | same; rows of holders | - | no |
| Family | family, parameters, solids, material ids | same; those collections | - | no |
| Component | component, overrides, family, host wall storey/axis; level, layout | same; Storey, Family, WallLayout | - | no |
| Mep | element; level | element; own row | - | no |
| MepClash | parents only | parents; false | - | no |
| Terrain | terrain, its pads | same; terrains/pads | - | no |
| Probe | element class, solid | solid dep; Solid | - | no |
| ClashSet | set, picks, storeys, hosting; probes | same; T | - | no |
| Rule | rule, members; runs, frames, rooms, zones | same; T | - | no |
| Envelope | spaces, conditions, walls/slabs/roofs thermal, levels, orientation; curtain walls and types (only via Solid parents); rooms, frames | `energy_envelope::dependency`; T | - (transitive) | no |
| EnergyTotals | climate per space; envelopes | same; T | - | no |
| Diagnostics | Storey/Building/Model/Energy/Data findings | per-scope dep; T | S5, S7 | yes |
| DiagnosticIndex | parents only | parents; false | - | no |
| StructuralAnalysis | structural collections; levels, layouts, solids, regions | whole collections; its `READS` | - | no |

## Cheap test-build guard (proposal, not written)
1. Unit test beside MG `READS`: every `ModelSnapshot` collection is in `READS` or an explicit not-read list (`issues, issue_comments, pins, numbers, underlay_chunks`; check `numbers` against naming), and `READS` contains every leaf `READS`. Milliseconds. Catches S1.
2. Law in MG/🧪️tests/♻️incremental, public `InferredField` only: over a rich fixture, delete or perturb one row at a time; cold-run before/after; for each node assert (a) value moved implies `dep_input`, parent list or a parent value moved, (b) `dep_input` moved implies `touched_by`. Rows × one cold run (seconds to a minute). Catches S2-S7 when the fixture holds the case.
3. Same file: for each node, `compute(declared parents) == compute(declared parents + all Family and Storey values)` (skip Storey, Properties and aggregate kinds). One extra compute per node. Catches C1, C2.

A hard failure on any undeclared snapshot-map read would need a recording wrapper around `ModelSnapshot` in every leaf signature: not cheap, not proposed.
