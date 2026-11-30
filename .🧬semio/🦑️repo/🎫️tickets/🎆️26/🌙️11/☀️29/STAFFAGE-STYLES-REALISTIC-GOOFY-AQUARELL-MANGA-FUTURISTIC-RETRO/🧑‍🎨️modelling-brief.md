# 🧑‍🎨️ Modelling Brief (one agent per style)

You handcraft ONE style for all six approval assets, so the style is consistent across assets.

Read first: `/Users/ueli/Documents/semio/CLAUDE.md`, then `📐️style-contract.md` (normative format) and `🎨️style-guide.md` (art direction) in this ticket folder, and the staffage README `S/README.md` (S = `/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage`), especially shapes, bones, front/plan views, solid placements, even-odd fill.

Assets (1:50, denominator 50, validRange 20–75):
`👤️humans/standing-adult`, `🌳️vegetation/apple-tree`, `🐕️animals/domestic-cat`, `🛋️furniture/cafe-chair`, `🚜️vehicles/city-car`, `🪑️objects/street-lamp`.

Deliverables:
1. Style document `S/🗂️catalog/🎭️styles/<style>/🔣️.json` (you own it): title/summary en+de, envelope tolerance, pens for "50", hatches, closed swatch palette (light + dark variant each), ink, paper, paint (StylePaint per contract). Design it FIRST, then keep every asset inside it.
2. One rendition per asset `S/🗂️catalog/<category>/<slug>/🎭️styles/<style>/🔣️.json` with representation "50": elevation, front and plan shapes, every shape bound to an existing bone of that asset's rig (rest-pose model metres, same frame as the realistic `representations["50"]`), with `swatch`, `tone`, `role`, `z`, `filled`; decisions en+de. Completely handcrafted: draw it yourself for this style (exaggerate, simplify, stylise per the guide) — never copy/transform the realistic shapes programmatically. Study the realistic 1:50 geometry and rig only to learn proportions, bone placement and pivots so poses still move correctly.
3. Keep the styled bounding box per view within the envelope tolerance of the realistic one; the three views must agree with each other (same widths/heights/depths across views).
4. Validate: once the schema agent's validator exists (`S/🔨️modules/🗂️catalog`, `validateRendition`), run it; until then validate against `S/🧬️schema/🎭️style/🔣️.json` when it appears. Render with the paint agent's script `🧰️render-approval.ts` in this ticket folder when it appears (see `🧾️paint-agent-report.md`), look at the SVG/PNG output yourself (rasterize with rsvg-convert to PNG and view it with the Read tool) and iterate until it is beautiful, unmistakably this style, and consistent across all six assets. Until the renderer exists, write a minimal ticket-local preview under `🧰️<style>-preview.py` that draws your shapes (rest pose) to SVG/PNG.
5. Also check a non-default pose of the human and the cat still looks right (shapes follow their bones).
6. Write `🧾️<style>-modelling-report.md` in the ticket folder: design decisions, palette, per-asset notes, validation results, remaining issues.

Rules: obey CLAUDE.md (shared live worktree, re-read before edit, no git writes, temp files in this ticket folder under `🧰️` / `🗑️generated/`). Do not edit realistic asset files, schema, depiction code or other styles' files. Don't stop to ask; take opinionated decisions.
