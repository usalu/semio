# Shared faults reported by the norm sessions, 2026-12-22 about 08:50

| # | Fault | Reported by | Kind |
| --- | --- | --- | --- |
| 1 | `agree_with_serde` (`🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs:387`) has no exception for `#[value(grouped, tag = "mutation")]` with `serde(untagged)`; EN 1997, EN 1998, EN 1999 may not compile in test builds | ISO 16757 | compile, urgent |
| 2 | The twin check skips twins that do not exist: drift 0 while three were missing; for VDI 3805 it compares 0 files and passes | EN 1995, VDI 3805 | false green |
| 3 | schema-sync does not compare the fields of tagged variants, so wrong field names (`rotation_deg`) stayed unnoticed | ISO 16757 | false green |
| 4 | mutation-aggregate does not notice a kind that is missing from the comparison | EN 1997 | false green |
| 5 | The schema scope catalogue walks into `units/` and would write three paths into a git-ignored copy; 117 scopes have to be regenerated once at the end | EN 1996 | tooling slot |
| 6 | The registry generator always imports two constructors, one warning for a table of own assumptions only | DIN V 18599 | small |
| 7 | `repo test-file` refuses `ndp-library-evidence` because of `__pycache__` in the case folder | EN 1999 | runner |
| 8 | Rule counts are off for EN 1995 and EN 1997; `insert-bindings` exceeds its limit of 239 rules | VDI 3805 | fixtures |
| 9 | `model:in` accepts a file and does nothing, without a message | VDI 3805 | user-visible |
| 10 | `orphans.json` lists included files, `#[path]` on inline modules is not followed | EN 1994 | tooling |
| 11 | Shared mechanics `slices` counts the weight of ponded water but not its horizontal thrust | EN 1997 | unsafe |
| 12 | EN 1992's `📸️snapshot/🦀️.rs` drifts in schema-sync | EN 1995 | norm |

## Catalogue tests without an open UI arena (12:35, found by EN 1991)

Tests that draw the reference tables build values too large for inline storage and need `FixtureUiArena::admit()` before `render`. Without it they panic in `collection-arena` ("requires its actual registered Source"). Added in the catalogue tests of the 14 other norms (EN 1995: in the helper `projected`), test code only, not compiled yet. Tests that draw small nodes pass without it (EN 1991: `an_unknown_body_key…`, `an_absent_selected_check…`). Opening it twice is allowed.
