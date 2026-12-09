# Handcrafted window fixes (2026-12-09)

Static work only (no build possible). Root `H` = `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted/`. The queued sweep must compile it. No fixture or test asserted any old text (grepped).

| # | Item | Result | Reason |
|---|---|---|---|
| 1 | DIN 18599 monthly balance | fixed | Added `PEAK_MONTH` ("peak month" / "Spitzenmonat") to the vocabulary. The text alternative now ends "; peak month Jul 1234 kWh". |
| 2 | EN 1999 drawings | fixed (real) | Plates are built in a frame with the origin at the bottom-left corner (doc of `section_plates`). The outline was raw, the plates were shifted by +(y0,z0), and the axes assumed a zero origin, so they only agreed at y0=z0=0. Now the outline and holes shift by -(y0,z0) and plates, HAZ and notes are unshifted, so all use the zero-based frame of the axes. |
| 3a | EN 1997 footing table twin | fixed | Outside the kern the table x is `[right - reach, right]` with q `[0, q_max]`, the same as the triangle. |
| 3b | EN 1997 footing load cases | fixed | `take(2)` removed, so editable rows cover every load case. |
| 4 | EN 1997 design approach | fixed | Explicit GEO-3 arm in `german_note`. The catch-all now returns the English note unchanged, so a missing translation is visible instead of wrong. |
| 5 | EN 1997 retaining wall | fixed | Heights use `format_number(..., cx.locale)`, so the German text has a decimal comma. |
| 6 | Raw tokens | partly fixed, partly not real | See below. |
| 7 | DIN 16798 chart | fixed | "Operative Temperatur Winter" / "Operative Temperatur Sommer". `comfort_model` is also mapped (`adaptive`, `fixed_hvac`). |

## Item 6 detail

- ISO 16757 geometry and ports: no vocabulary existed. Added `medium_word`, `port_type_word`, `shape_word` and `dimension_word` to `📇️iso16757/H/🧮️projection/🦀️.rs`, with values from the norm's own check vocabularies (medium: water, air, oil, steam, glycol, refrigerant, other; port type: inlet, outlet, inOutlet, sensor, other; primitive: box, cylinder, sphere; dimensions: width, height, depth, radius). Unknown tokens fall back to the raw token. Used in the ports window (sentence, group label, table) and in the geometry window (tree, placed primitives, connection points, body dimension rows).
- EN 1998 elements: role and material mapped to bilingual words (local tables in the window).
- DIN 4108 solar input: orientation mapped (N..NW), copying the labels of the editor field meta, whose table is private to that module.
- DIN 16798: comfort model mapped (see 7).
- Not real: ISO sheet `row.kind` is already localised (`kind_term(locale)`) and variant names are ids. VDI 3805 `status` and `domains` are already localised (`status_term`, `domain_term`). DIN 4108 thermal bridges already map every known Beiblatt 2 category, and the raw fallback is only for unknown tokens.
- Unsure and left alone: the ISO surface `purpose` (free text, no vocabulary), the parameter binding rows (ids and expressions), and the reference `geometry_id` (an id). They are data, not enum tokens. Also untouched: the VDI sheets title "(Blätter)" (audit finding 23) and the finding 4, 7, 11, 12, 17 items, which were not in this brief.

## Changed files

- `⚡️din18599/H/🏷️vocabulary/🦀️.rs`
- `⚡️din18599/H/🪟️windows/⚖️monthly-balance/🦀️.rs`
- `🪶️en1999/H/📐️drawings/🦀️.rs`
- `🌍️en1997/H/🦶️footing/🦀️.rs`
- `🌍️en1997/H/🎯️design-approach/🦀️.rs`
- `🌍️en1997/H/🧱️retaining-wall/🦀️.rs`
- `📇️iso16757/H/🧮️projection/🦀️.rs`
- `📇️iso16757/H/🪟️windows/🔌️ports/🦀️.rs`
- `📇️iso16757/H/🪟️windows/📐️geometry/🦀️.rs`
- `🫨️en1998/H/🧩️elements/🦀️.rs`
- `🧱️din4108/H/🪟️windows/☀️solar-input/🦀️.rs`
- `🌬️din16798/H/🪟️windows/🌡️comfort-chart/🦀️.rs`
