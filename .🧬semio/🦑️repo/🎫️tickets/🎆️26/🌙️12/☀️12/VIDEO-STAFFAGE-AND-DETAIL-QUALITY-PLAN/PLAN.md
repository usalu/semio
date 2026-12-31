# Plan: fix staffage, detail level and composition in the energy videos

Source: reviewer feedback pasted on 2026-12-12. The `repo` MCP was not connected, so this folder has no `ticket.json`; the repo tool should adopt it later.

## 1. What the feedback says, and what it means in the code

| Feedback | Likely cause in this repo | Evidence from this session |
|---|---|---|
| Scenes look odd, no staffage | Scenes are single small diagrams with large empty areas; furniture and people are placed ad hoc per scene | Cooling devices, Heizlast house and recap house had 1–3 figures; the catalog has 155 assets (12 furniture, 24 appliances, 15 objects, 18 components, 27 humans) that are barely used |
| Detail level of modelling mismatches (new windows low quality and wrong, not full wall width) | `detail_house_windows` draws a procedural window glyph; `house_section` wall is 0.14·s thick but the window reveal/sash is drawn at a different depth, so it does not span the wall | Probe: wall 0.288 vs window `depth` 0.365 at s = 1.6; windows read as stickers on the wall |
| Composition very unnatural | Subject sits mid-canvas with labels floating at hard-coded coordinates; no shared layout grid | Many scenes patched with absolute `np.array([x, y])` positions; collisions found and fixed one by one (formula panels, tags, legends) |
| Sun-shading staffage worse proportioned | Raffstore built procedurally per clip, not from the `external-venetian-blind` catalog component, and scaled with a per-scene `unit` | Raffstore touched in commits 762-era and ca2e04a |
| Some staffage extremely large and cut | Figures scaled far outside their designed zoom; insets/zooms of staffage (e.g. the removed "Detail A", 9× balcony zoom) | `lod_scope`/LOD exists but nothing asserts scale or crop bounds |
| Prompts too large/unspecified/cheap models | No written acceptance reference per scene | This session's fixes were reactive, one screenshot at a time |

## 2. Can I achieve the reference level (Fingerübung Heizen Kühlen quality)?

Honest answer: I can deliver the measurable parts (geometry invariants, staffage scale/crop limits, catalog-based assemblies, layout grids, collision checks) and I can compare frames against the reference. I cannot judge illustration taste on my own, so the plan has a **pilot gate**: three scenes are redone zero-shot against the reference, you look at them, and only then do I scale to all videos. If the pilot is not clearly better, you take over and I only supply the checks from sections 4 and 6.

## 3. Definition of done for every scene (acceptance checklist)

1. **Scale lock**: every person, desk, radiator and component is placed through `room_metre` in true metres; a person is 1.5–1.9 m; no staffage is drawn above its designed zoom (catalog `scale`/LOD) and none is cropped by the frame or by a mask.
2. **Construction fidelity**: walls, windows, roofs and shading come from catalog components or the shared kit (`tilt-window`, `external-venetian-blind`, `etics-brick-wall-*`, `solid-brick-wall-1960`, `cantilever-balcony`, `panel-radiator`), not scene-local shapes.
3. **Window rule**: glass, frame and reveal span the full wall thickness from inner to outer face; sill and lintel align with the slab and storey heights.
4. **Staffage density**: each room type has a minimum set (living/office: 2 people + 2 furnishings; kitchen: table + appliance; plant room: appliance + pipes), placed with keep-out zones so nothing overlaps walls, windows or labels.
5. **Composition**: subject uses the free band (SAFE_* limits), is optically centred, labels attach to leaders, nothing collides with the formula panel or caption; verified by `LAYOUT_CHECK=1` plus frame review.
6. **No hatching, layer lines only** in walls (your earlier request).

## 4. Work packages

**A. Reference and pilot (gate)**
- A1. Read the Fingerübung PDF and the tiny-home picture; write `REFERENCE-SPEC.md` (line weights, layer depiction, furniture density, annotation style, colour use).
- A2. Redo three pilot scenes from scratch against it: heating fundamentals room (Beat 1), cooling devices room, ventilation need room. You review before anything else starts.

**B. Shared building kit (visuals module, schema-first, one place)**
- B1. Window: rebuild `detail_house_windows` so frame, glazing and reveal fill the wall thickness; add geometry tests (language-agnostic JSON cases): window span equals wall span, sill/lintel heights, no gap at either face.
- B2. External shading: replace the procedural Raffstore with the catalog `external-venetian-blind` cast at true proportions; test height/width ratios against the catalog.
- B3. Wall/roof/eave assemblies and balcony from the catalog components; unify with the envelope outline fix done today.
- B4. `furnished_room(kind)` helper: picks catalog furniture, appliances and humans for a room type, scales in metres, applies keep-out zones; tests: figure heights, no overlap with walls/windows, all items inside the room.
- B5. Layout helper: named grid slots (left diagram, right data, bottom formula) so scenes stop using absolute coordinates.

**C. Staffage audit tool**
- C1. Script (in the repo tool, no ad hoc scripts) that scans every clip for staffage calls and reports unit/zoom versus design scale, mirror, crop against frame, LOD level, and missing scale lock; output as a markdown table.
- C2. Fix every offender first (oversized or cut staffage), starting with the worst.

**D. Per-video passes** (one scene per task, each with its own spec and screenshots; order by visibility)
1. Heating: fundamentals, conduction, convection, solar gains, internal gains, calculation
2. Cooling: internal gains, solar radiation and shading, heating comparison, transmission/humidity, summer strategy, system sizing
3. Ventilation: need, volume, heat flow, natural, mechanical, handoff
4. Physics fundamentals
5. Demand: recap, regulations, practice, primary energy, certificate, system losses

**E. Verification (automated first, human last)**
- Unit tests for B1–B4 and C as language-agnostic JSON cases with one third-party cross-check each (CLAUDE.md rule).
- `LAYOUT_CHECK=1` plus crop-bounds check per beat.
- Contact sheets of every beat reviewed by a separate review agent; I do not view PNGs in the lead session (token cost, your earlier note).
- You sign off per chapter; only then final renders (`repo` render with `--profile final`).

**F. Process rules (from the feedback)**
- Small, precisely specified tasks; one scene or one component per task; no sweeping repo-wide prompts.
- Use the strongest model for modelling work and keep a written spec per task.
- Re-read files before editing (shared worktree); work inside a ticket per work package.

## 5. Sequence and effort

Week 1: A (reference, pilot), B1, B2, C1. Gate: your review of the pilot.
Week 2: B3–B5, C2, heating pass.
Week 3: cooling, ventilation passes.
Week 4: physics, demand, verification sweep, final renders.
Effort is dominated by B (kit) and the 40+ scenes in D; B and C make D cheap and checkable.

## 6. Git request in the feedback (squash, cherry-pick, micro-commit)

I did not do this. CLAUDE.md forbids git commands that modify the repository or working tree in this shared worktree; only the archivist machine does that, and only through the `commit`/`micro-commit` skills. The changes from this session are uncommitted in the working tree (cooling toaster/desk/lights, heating fundamentals sections 1.1–1.2, R/U/Q scenes, conduction clip, ventilation need/limits, physics Detail A removal, demand air arrows, envelope outline). If you tell me this machine is the archivist, I can prepare the squashed micro-commit; otherwise the archivist should run it. I can also list the changed files grouped by video so the reviewer sees how many lines were added and where.
