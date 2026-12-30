# Preflight warning for rotated artwork at page trim

Layout already reports missing links, modified or low-resolution assets, missing stories, overset text and text without suitable font coverage. The page-boundary warning had one reproducible geometry gap. It used the frame’s unrotated width and height, while export draws a rotation around the frame center. A visible 20 × 14 point frame that touches the right edge of a 100 × 100 point page extends beyond trim after a 45° rotation. Some frames also falsely warned when the authored rectangle began outside but rotated wholly inside.

The preflight panel’s existing `object.out_of_bounds` warning now compares the rotated frame extents with the physical page trim. It retains the frame and page IDs, localized text, and warning severity. A scale-relative floating-point allowance keeps exact edge contact from being treated as clipping. This is a geometric check on frame bounds. Paint that extends beyond the frame itself has its own bounds considerations.

The [fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🚦️preflight/🧪️tests/🔬️unit/trim-bounds.json) covers right and top clips, rotated containment, exact edge contact, the existing axis-aligned warning, and a hidden frame. The old predicate disagreed with four visible fixture cases in `20261227T074009839Z-49118-w8rg4v`. The current Rust geometry compiled directly with the pinned compiler and matched all seven cases in `20261227T074049278Z-50746-tnx9ub`. The same run parsed the full preflight panel and unit test. The independent Canvas DOMMatrix oracle transformed each corner and matched the fixture in `20261227T074000407Z-48632-1j88sy`.

The application-level integration test verifies each returned issue and whether the hidden frame contributes one. It remains pending native test capacity. The changes are in the live preflight owner, outside the pinned POC inputs.

```text
repo tools exec --light node -- <ticket>/preflight-trim-oracle.mjs <preflight>/🧪️tests/🔬️unit/trim-bounds.json
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-panels preflight_reports_frames_cut_by_the_trim_after_rotation
```
