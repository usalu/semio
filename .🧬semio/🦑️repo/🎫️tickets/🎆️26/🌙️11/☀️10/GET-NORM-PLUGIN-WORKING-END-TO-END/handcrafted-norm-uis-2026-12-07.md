# Handcrafted UIs for every norm (2026-12-07)

## Finding

All 15 norm apps (EN 1990–1999, DIN 4108, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805) are thin wrappers over one generic shell in `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface`:

- every editor declares `semio_s_plugin_norm_app_surface::edit_mode_definition()` (one shared `edit` mode);
- every layout is `visual_layout_with(variant, …)` with the same five roles (outliner, viewport, properties, checks, diagrams) and the same 22/50/28 split; the viewer uses `view_layout_with`;
- the properties, outliner and checks windows are the generic `render_inspector_with_cases`, `render_outliner_document`, `render_checks_with`, with only the window id and label changed.

Only the scene projection and the diagram set differ per norm. An engineer opening DIN 4108 sees the same workspace as one opening EN 1993. This does not satisfy "every UI is handcrafted for the specific norm".

## Target

Every norm app (editor and read-only viewer) is a workspace designed for the workflow of that standard:

1. **Own modes.** The modes follow the workflow of the standard (for example EN 1991: Imposed, Snow, Wind, Thermal and accidental). No call to `edit_mode_definition()`.
2. **Own layout per mode and device.** Desktop first, then mobile, then tablet. Handcrafted window trees per mode. No call to `visual_layout_with` / `view_layout_with` / `visual_layout_roles` from the norm app.
3. **At least one signature window** that draws and edits the domain object of the standard directly (a section, a layer stack, a spectrum, a product sheet). It commits through the existing event-sourced commands (`set_field`, `set_fields`, `insert_item`, `remove_item`, `apply_remedy`); no new state outside the mutations.
4. **Norm vocabulary.** Window titles, column headers, groups and empty states use the terms of the standard in English and German (for example "Bauteilaufbau", "Glaser diagram / Glaser-Diagramm", "Bemessungsspektrum"). Inspector groups are ordered as the standard orders its clauses.
5. **Shared pieces only as building blocks.** The checks list, inspector controls, canvas lowering, selection mirror, live lanes and accessibility helpers stay shared. The composition, windows, groupings, layouts, modes and labels are per norm.
6. **Accessibility and i18n.** Every signature drawing has a text alternative and a table twin, keyboard operation, en/de labels, no colour-only status, 24 px / 44 px targets.
7. **Tests.** Per norm: a language-agnostic fixture `🧪️tests/🖐️handcrafted/🔣️.json` under the editor that lists the modes, the windows of each mode and the signature window ids, and a Rust test that checks the app definition against it; unit tests for the signature window rendering (en and de) and for each command it emits.

## Signature workspaces

| Norm | Modes | Signature windows |
|---|---|---|
| EN 1990 | Combinations, Reliability, Fatigue | Combination matrix (actions × combinations with γ and ψ, editable cells); reliability panel (CC/RC class, β target, K_FI) |
| EN 1991 | Imposed, Snow, Wind, Thermal and accidental | Snow: roof shape with μ₁/μ₂ drifts and zone; Wind: façade and roof pressure zones A–J with c_pe; Imposed: category table with q_k/Q_k |
| EN 1992 | Sections, Members, Serviceability | RC section designer (concrete outline, rebar layout, cover), strain/stress block, M–N interaction; crack width panel |
| EN 1993 | Members, Connections, Stability | Profile view with catalogue picker and section class per part; buckling curve chart with χ point; bolted connection layout (pitch, edge distances) |
| EN 1994 | Beams, Shear connection, Slabs | Composite section (slab, sheeting, steel, plastic neutral axis); stud layout along the span with degree of shear connection |
| EN 1995 | Members, Connections, Fire | k_mod matrix (service class × load duration); member with notch; dowel/nail connection layout; charring depth |
| EN 1996 | Walls, Concentrated loads, Lateral loads | Wall panel elevation with openings and supports; eccentricity at top/mid/bottom; slenderness reduction Φ |
| EN 1997 | Ground model, Foundations, Retaining | Soil profile log (layers with γ, φ′, c′, groundwater); footing with pressure distribution; design approach DA 2* panel |
| EN 1998 | Site and spectrum, Building, Elements | Design spectrum editor (a_g, ground type, q, S_d(T)); storey stack with masses, drifts and storey shears |
| EN 1999 | Members, HAZ and welds, Stability | Aluminium section with heat-affected zones shaded; alloy/temper picker; buckling class panel |
| DIN 4108 | Bauteilaufbau, Feuchteschutz, Sommerlicher Wärmeschutz, Wärmebrücken | Layer stack editor (drag thicknesses) with U-value; temperature profile and Glaser diagram; solar input value S panel; ψ list |
| DIN EN 16798 | Rooms, Comfort, Ventilation | Room table by category I–IV; adaptive comfort chart (running mean outdoor vs operative temperature); ventilation rate calculator (per person + per area) |
| DIN V 18599 | Zones, Balance, Systems | Zone tree with usage profiles; monthly balance bars Q_h/Q_c; system chain (generation → storage → distribution → transfer) and energy flow to primary energy |
| ISO 16757 | Catalogue, Product, Ports | Class hierarchy browser; product geometry preview (symbolic/detailed); property sheet; connection ports |
| VDI 3805 | Sheets, Product families, Performance | Sheet (Blatt) selector; variant matrix of a product family; performance curve (pump curve, radiator output) |

## Ownership

| Stream | Norms | Plugin |
|---|---|---|
| A | DIN 4108, DIN EN 16798 | `norm` |
| B | DIN V 18599 | `norm-energy` |
| C | ISO 16757, VDI 3805 | `norm` |
| D | EN 1990, EN 1991 | `norm-eurocode` |
| E | EN 1997, EN 1998 | `norm-eurocode` |
| F | EN 1992, EN 1993, EN 1994 | `norm-eurocode-structural` |
| G | EN 1995, EN 1996, EN 1999 | `norm-eurocode-materials` |

Each stream reports in `handcrafted-ui-<stream>-2026-12-07.md` in this ticket.
