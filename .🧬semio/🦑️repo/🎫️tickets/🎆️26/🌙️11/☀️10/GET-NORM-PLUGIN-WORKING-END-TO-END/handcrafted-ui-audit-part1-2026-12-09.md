# Handcrafted UI audit, part 1: EN 1990 to EN 1997 norm plugins

Date: 2026-12-09. Read-only audit. No source files were edited, no builds or git commands were run.

Root: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/`

## Method and scope notes

- Windows were found by listing `✏️editor` and `👁️viewer` trees, then reading window sources, module doc lines and the `render_*` calls.
- Norm-specific content was judged from the per-norm scene, diagram and model crates each window calls, and from the handcrafted kits.
- Some windows are not in `🪟️windows/` folders. For EN 1995 to EN 1997 the signature windows are declared inline in `🖐️handcrafted/🦀️.rs` as `WorkspaceMode` trees, shared by editor and viewer (`workspace(viewer: bool)`). EN 1992 to EN 1994 use a `signature` kit under `🪟️windows/🖐️signature/`.
- Modes: EN 1992 to EN 1994 have one `✏️edit` mode. EN 1995 to EN 1997 have several modes (`members`, `connections`, `fire`; `walls`, `concentrated`, `lateral`; `ground`, `foundations`, `retaining`), each with its own window layout per device class.
- Not verified: the rendered output, the 3D colour legend in the shared viewport, and the full bodies of the EN 1997 signature windows (only the workspace header and mode declarations were read).

## Audit table

Legend. Handcrafted: **N** = norm-specific content only through the shared kit or renderer, **G** = generic shared placeholder. "Shared renderer" means the body calls `render_diagrams`, `render_viewport_panel` or `render_text` from `app-surface`, with the diagram or scene data coming from the norm's own crates. en/de: all user-visible titles and chrome use `LocalizedLabel::native(en, de)` or `chrome(en, de, locale)`. a11y: diagrams publish image nodes described by a table twin (shared `render_diagrams`); status uses glyph plus label (shared checks utilisation bar).

| Norm | Window (mode) | Editor / Viewer | Handcrafted? | en/de | a11y notes |
|---|---|---|---|---|---|
| EN 1990 | standard (`🧰️standard`) | E | G: `StandardWindows::new` over `ENTITY_KINDS` only | yes (entity labels) | inherits shared outliner; no norm content |
| EN 1990 | diagrams | E, V | N data, shared renderer (combination matrix, psi, FORM) | yes | table twin via shared renderer |
| EN 1990 | viewport | E, V | N scene, shared `render_viewport_panel` | yes | 3D colour only in shared viewport; legend not verified |
| EN 1991 | standard | E | G (same as 1990) | yes | as above |
| EN 1991 | diagrams | E, V | N data (q_p, c_pe, snow, fire, silo) | yes | as above |
| EN 1991 | viewport | E, V | N scene (wind, snow, traffic, crane, silo) | yes | as above |
| EN 1992 | standard | E | G | yes | as above |
| EN 1992 | diagrams | E, V | N data (ties, bond, shear, fatigue, creep, fire, etc.) | yes | doc comment is stale (copied from EN 1993) |
| EN 1992 | viewport | E, V | N scene, shared renderer | yes | doc comment says "steel scene" (stale) |
| EN 1992 | section (RC section designer) | E, V | N: keys `rc-section`, rebar gestures | yes (`Stahlbeton-Querschnittseditor`, rebar lead) | gestures as plain data, text alternative and table twin |
| EN 1992 | strain (strain and stress block) | E, V | N: key `stress-block` | yes | table twin of depth, strain, stress |
| EN 1992 | interaction (M–N) | E, V | N: key `interaction-my-n` | yes | table twin of polygon |
| EN 1992 | crack (crack width) | E, V | N: keys `crack-width-moment`, `crack-pattern` | yes | rebar layer gestures; labels `Zug`/`Druck` paired |
| EN 1993 | standard | E | G | yes | as above |
| EN 1993 | diagrams | E, V | N data (buckling, LTB, M–N, S–N, fire) | yes | as above |
| EN 1993 | viewport | E, V | N scene | yes | as above |
| EN 1993 | profile | E, V | N: section catalogue picker, `sectionId` | yes | ok |
| EN 1993 | buckling | E, V | N: a0–d curves, length factors 0.5/0.7/1.0/2.0 | yes | markers plus gesture rows |
| EN 1993 | connection (bolted) | E, V | N: bolt pattern, Ø steps | yes | gesture labels pair `rows`/`Reihen` |
| EN 1994 | standard | E | G | yes | as above |
| EN 1994 | diagrams | E, V | N data (stud, slab, plastic blocks, b_eff) | yes | doc comment is stale (copied from EN 1993) |
| EN 1994 | viewport | E, V | N scene | yes | doc comment says "steel scene" (stale) |
| EN 1994 | composite | E, V | N: steel section picker, slab and sheeting gestures | yes | ok |
| EN 1994 | studs | E, V | N: stud layout, insert/remove gestures | yes | station markers; gesture text paired |
| EN 1994 | slab | E, V | N: slab span, thickness, sheeting | yes | ok |
| EN 1995 | standard | E | G | yes | as above |
| EN 1995 | diagrams | E, V | N data (k_mod, k_c, deflection, Johansen) | yes | as above |
| EN 1995 | viewport | E, V | N scene (timber) | yes | as above |
| EN 1995 | notch (members mode) | E, V | N: EN 1995-1-1 6.5.2 drawing and rows | yes (`Endausklinkung`) | ok |
| EN 1995 | k_mod matrix (members mode) | E, V | N: service class × load duration (Table 3.1) | yes | ok |
| EN 1995 | fastener layout (connections mode) | E, V | N: dowel/nail plan, Section 8 | yes | ok |
| EN 1995 | charring depth (fire mode) | E, V | N: EN 1995-1-2 4.2 | yes | ok |
| EN 1996 | standard | E | G | yes | as above |
| EN 1996 | diagrams | E, V | N data (eccentricity, Φ, N_Ed vs N_Rd, M–N) | yes | as above |
| EN 1996 | viewport | E, V | N scene (masonry, yield-line) | yes | as above |
| EN 1996 | wall panel (walls mode) | E, V | N: openings, supports, clauses 5.5.1.2, 8.1.2 | yes | ok |
| EN 1996 | Φ slenderness (walls mode) | E, V | N: top, middle, bottom stations, 6.1.2.2 | yes | ok |
| EN 1996 | eccentricity (concentrated mode) | E, V | N: stations and loads, 6.1.3 | yes | ok |
| EN 1996 | lateral actions (lateral mode) | E, V | N: wind and earth action, 6.3 | yes | ok |
| EN 1997 | standard | E | G | yes | as above |
| EN 1997 | diagrams | E, V | N data (earth pressure, CPT/SPT, bearing, load–settlement) | yes | as above |
| EN 1997 | viewport | E, V | N scene (ground model, piles, slopes) | yes | as above |
| EN 1997 | soil profile log (ground mode) | E, V | N (declared in workspace, body not read) | expected yes | not verified |
| EN 1997 | footing (foundations mode) | E, V | N (declared, body not read) | expected yes | not verified |
| EN 1997 | design approach (retaining mode) | E, V | N (declared, body not read) | expected yes | not verified |
| EN 1997 | retaining wall sheet (retaining mode) | E, V | N (declared, body not read) | expected yes | not verified |

Notes on the table:
- EN 1990 and EN 1991 have no signature windows: no norm-specific editing gestures. EN 1992 to EN 1997 do.
- Standard windows (`StandardWindows`) are identical in shape across all eight norms (13 lines each). They are generic placeholders.
- No window file contains a single-language user-visible string. The grep for `render_text("…")` and `chrome("…")` with one argument found nothing. Bilingual pairs are consistent.

## Prioritized gap list

1. **P1. Standard windows are generic in all eight norms.** The checks, outliner and properties windows are `StandardWindows::new(norm, ENTITY_KINDS)`. No norm-specific checks view, clauses, quantities or domain terms. Fix: give each norm its own checks/outliner body that shows its clauses and quantities.
2. **P1. EN 1990 and EN 1991 lack signature (handcrafted editing) windows.** Compared with EN 1992 to EN 1997, their editors only offer diagrams and viewport. Fix: add handcrafted signature windows (e.g. EN 1990 combination matrix and psi chart, EN 1991 snow and wind actions) through a `🖐️handcrafted` kit.
3. **P2. Stale copy-pasted doc comments in EN 1992 and EN 1994.** The diagrams windows say "buckling curves, LTB, M–N interaction, classification, S–N and fire curves" (text from EN 1993), and the viewports say "steel scene". The bodies are correct (EN 1992 ties/bond/shear; EN 1994 stud/slab/effective width), so only the docs are wrong. Fix the module docs so later editors do not copy the wrong description.
4. **P2. Diagrams and viewport windows are shared-renderer shells.** Every norm's diagrams and viewport call the shared `render_diagrams` and `render_viewport_panel`; norm specificity lives in data crates. This is acceptable, but the titles, insert palettes and legends are shared. Fix: let each norm supply its own legend and insert palette text where the norm needs them.
5. **P2. Viewer parity is uneven.** The viewers for EN 1990, EN 1991, EN 1995, EN 1996 and EN 1997 expose only diagrams and viewport (read-only); the EN 1992 to EN 1994 viewers add the read-only signature set. Confirm this is intended.
6. **P2. Colour-only utilisation in the 3D viewport is unverified.** Utilisation colouring in the viewport is not shown to be backed by text or glyphs. The checks window does use glyph plus label (`UtilisationBand::glyph` and `status_label`). Fix: confirm a text legend exists in `viewport3d` lane overlays for each norm.
7. **P3. Not verified.** EN 1997 signature window bodies (soil profile log, footing, design approach, retaining wall) were not read in full. Their bilingual chrome and a11y text need a direct check.

## Coordinator Correction (2026-12-09)

Gap 2 is wrong. EN 1990 and EN 1991 keep their handcrafted windows at subset level in `✳️any/🖐️handcrafted/`, shared by the editor and the viewer, and wired through `handcrafted::workspace` and `handcrafted::window_definitions` in `create_en1990_app` and `create_en1991_app`.

- **EN 1990:** `⚓️actions`, `🧮️combination-matrix`, `🛡️reliability-panel`, `🔄️fatigue-spectra`.
- **EN 1991:** `🏢️imposed-categories`, `🌬️wind-zones`, `❄️snow-roof`, `🌡️thermal-accidental`.

Both are norm-specific. The generic `🧰️standard` windows (outliner, properties and checks) are shared framework chrome by design. The handcrafted signature windows sit next to them.
