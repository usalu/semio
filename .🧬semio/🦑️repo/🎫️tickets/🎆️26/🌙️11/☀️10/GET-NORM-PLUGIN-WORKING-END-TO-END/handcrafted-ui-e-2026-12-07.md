# Handcrafted UIs, stream E: EN 1997 and EN 1998 (2026-12-07)

## Status

Code, fixtures, tests and READMEs are written for both norms, editor and viewer. Compilation and tests are NOT verified yet: the capacity scheduler queued every check behind other streams (log: `🗑️generated/stream-e/check-en1997-editor.log`). The first, unwrapped `repo cargo check` produced no output in 30 minutes and was stopped. See "Verification" at the end for the last known state.

## What was built

Shared building blocks used: `Pane`, `Workspace`, `register_workspace` (app-surface `🖐️handcrafted-workspace`) and the signature kit (`🧾️panels/🖐️handcrafted-signature`: choice rows, field rows, insert/remove rows, status rows, `render_signature_window`, `pick_diagrams`). No app-surface or shell-hook module was edited.

### EN 1997 (`🌍️en1997/.../✳️any/🖐️handcrafted`)

- Modes: ground, foundations, retaining. Own desktop, tablet and mobile pane tree per mode; the viewer drops properties and outliner.
- Signature windows:
  - `soil-profile`: hatched layer column (soil type by hatch and word), groundwater grip bound to `groundwaterLevel` (marker commits through `setFields`), layer rows with gamma, phi', c', c_u, add and remove rows, table twin.
  - `footing`: section with contact pressure (trapezoid inside the kern, triangle outside), governing load case, check status rows, width grip bound to `footings[id=F].width`, editable geometry and load rows.
  - `design-approach`: approach and design situation as choice rows, the partial factor sets of the approach (names only, no invented factor values), annex and category rows, pass, warning and fail counts as glyph plus word.
  - `retaining-wall`: earth pressure drawing of the scene, regime and wall movement choice rows, geometry, backfill, action and seismic rows.
- Editor: wires the four windows, `handcrafted::diagrams` is added to the live diagram set so the grips commit.
- Viewer: same windows read-only (no controller, no meta function).

### EN 1998 (`🫨️en1998/.../✳️any/🖐️handcrafted`)

- Modes: site (Site and spectrum), building, elements.
- Signature windows:
  - `design-spectrum`: spectrum drawings of the scene (`spectra:`, `plateau-de:`) with table twin; ground type, spectrum type, importance class (EN annex) or subsoil combination (DE annex) as choice rows; `site.aGr` or `site.sApR`; corner parameters; per building T1 and per system q (editable `q0`), S_d(T1), F_b.
  - `storey-stack`: storeys top down with seismic mass, shear per direction against shear resistance, drift against `drift_limits_m`, status glyph plus word, editable height, permanent load, drift and resistance, add and remove storey, shear and drift drawings of the scene (drift grips already bound in the scene).
  - `elements`: members per building with role, material, minimum dimension, detailing flag, check status, editable section and stiffness rows, add and remove member.
- The existing scene diagram set already carries the spectrum and storey drawings with bound markers, so the editor diagram closure is unchanged for EN 1998.

### Removed

The old `definition`, `layout`, `layout_for` of `🎭️modes/✏️edit` and `🎭️modes/👁️view` for both norms, and their two layout tests (they asserted the five-window layout). No compatibility layer. The mode modules now only mount the generic windows the workspace arranges.

## Accessibility and language

Text alternative, table twin and screen-reader nodes come from `render_signature_window`; choice rows carry the glyph and the word "selected"; every status is glyph plus word; all rows are tree items with actions (keyboard operable). All labels, vocabulary and notes exist in English and German.

## Tests

- Fixtures: `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json` in both editors (modes, windows per mode for editor and viewer, signature window ids, vocabulary en and de, commands per window).
- Rust: `✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs` (new `handcrafted` test target): workspace against fixture, app definition against fixture, `app_disagreement` law, signature-first layout per mode and device, en and de vocabulary without leaks, text alternative and glyph, commands per window, and the real commands `setField`, `insertItem`, `removeItem` against the live document. Viewer: `the_viewer_is_built_from_the_registered_workspace` in the viewer unit tests.
- Pure unit tests in `🖐️handcrafted/🧪️tests/🔬️unit/🦀️.rs` of each norm.
- New test harness `✏️editor/🧪️tests/🧰️context` in both editors.

## Known limitations

- `applyRemedy` is raised by the generic checks window only; the signature windows show status rows but no remedy chips.
- DA2* wording ("partial factors on the effects of actions") is taken from the name of the approach in EN 1997-1 2.4.7.3.4 and is unverified against the standard text; no factor values appear.
- EN 1998 model carve is not landed; I did not touch it.
- Row caps (12 layers, 4 footings, 3 walls, 3 buildings, 12 storeys, 24 members) follow the 32-item list capacity.

## Verification

Pending, see Status. Update below when the builds finish.
