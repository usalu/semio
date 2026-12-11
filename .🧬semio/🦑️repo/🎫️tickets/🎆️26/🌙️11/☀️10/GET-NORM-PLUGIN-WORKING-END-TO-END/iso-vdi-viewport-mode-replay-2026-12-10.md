# ISO 16757 and VDI 3805 Viewport Route Replay

The signed Base replay in `🗑️generated/norm-final-root-browser.log` shows ISO 16757 shell ready, one archive receipt, no reported runtime faults or failed requests, and no drawn canvas after 240 seconds. The authored ISO editor workspace `🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted/🦀️.rs` starts in Catalogue (classes, sheet, checks), while Product mounts the viewport. The VDI workspace `🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted/🦀️.rs` starts in Sheets, while Product families mounts the viewport. Both defaults are intentional.

The route case table now selects `viewportMode: product` for ISO and `viewportMode: families` for VDI. The existing browser driver selects that declared mode by the exact localized-independent mode action after the first archive receipt and before requiring a drawn canvas; archive, picker revision, fault, and locale checks are unchanged. A new neutral regression cross-checks each case against its own authored, language-agnostic editor layout fixture: the default excludes the viewport, the selected mode contains it, and both English and German mode labels are present. It failed before the case-table change.

`repo tools exec --light bun -- test ./✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts` passed 6 tests / 85 assertions, including the independent Python verdict oracle; 16 browser tests were skipped without a server. Signed replay of both routes against the held Base bytes remains outstanding pending the coordinated browser slot.


## Signed replay and VDI display

Held `181f4fa150a9` on managed port 6057: ISO passed both locales in 42.0s; VDI drew and completed archive receipts and revisions 1:1, 1:2, 1:3 with no faults, but German exposed raw `flange`. Both family matrix and attributes use the shared `Cell::shown` projection. It now resolves known connection codes through `CONNECTION_TYPE_ROWS`, leaving raw values and unknown codes unchanged. The editor fixture covers all four canonical labels and unknown fallback; an independent JSON/table comparison passed all five cases. Extracted production Rust witness was prepared, but managed rustc was cancelled while waiting for capacity (3584 MB), so no Rust execution or corrected signed replay is claimed.
