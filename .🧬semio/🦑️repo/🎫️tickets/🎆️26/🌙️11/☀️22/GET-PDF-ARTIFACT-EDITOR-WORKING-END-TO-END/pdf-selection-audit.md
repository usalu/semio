# PDF selection surface audit

Static inspection found that `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs` builds selection actions on every nonempty selection (lines 157–159). The action serializes every selected page as a comma-separated string and requires it to fit one `UiText` (lines 207–215). With the 512-byte limit, pages 1–155 occupy 511 bytes while pages 1–156 occupy 515 bytes. The 156-page selection therefore returns `pdf.thumbnails.args` and prevents the thumbnail surface from assembling.

A small native regression fixture uses 156 blank pages and paper IDs p0 through p155. Check the 155/156 boundary and that every action preserves all selected pages. Use serde_json to decode the actions and compare the resulting set to an independently constructed set; avoid timing assertions. This is a static finding, not a measured latency result.
