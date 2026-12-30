# Carrying position graphics into another bill

In Export, open **Position graphics** or **Supporting files** and choose a file or a saved original revision. Open **Match graphics by position code**. Compare the source information with the title shown at the destination. A shared code alone does not establish that two projects describe the same work.

Use **Select matches** or select individual checkboxes. **Change position** allows an explicit assignment, including for a graphic with no destination match. Search by title, code or the item's number in the current list. For example, `#2` means the second item, counting only bill items. Finish or cancel the reassignment before applying the selection. **Include selected** adds the reviewed files to this export and closes the file browser. The destination beside a single-file inclusion button reflects the current destination in the export panel.

The matching list is paged in groups of twelve. Selections persist across pages. Identical item codes can match only when the destination code is unique. The matcher never equates different padding, punctuation or spacing. A reused source graphic generates a separate copy for each selected placement. Colliding filenames get numeric suffixes. The export validates filenames and aggregate sizes before accepting the group. Target-format constraints, including ONLV size and label limits, still apply. The verified links panel shows the published codes after any export-specific renumbering. Sending an unpriced copy requires a separate content review.

## Formats

- [GAEB and ONLV](graphic-codes.md) use the document’s native position associations. X31 extraction supports explicit quantity references. It does not create a measurement editor.
- [PDF and Layout](graphic-published-codes.md) use checked item associations. The browser does not infer a position from a filename or page location.
- [CRBX](sia-position-files.md) retains ordinary ZIP members and optional Semio position metadata. Keep Semio data to retain these links. Standard-only exports require detaching the images first. An independent SIA reader may ignore or remove these links.
- A CRBX whose position manifest no longer matches the E1S or linked graphic bytes shows a warning at browser import. Its bill can be reviewed and individual files can be extracted without trusting old assignments. The package editor disables changes. A fresh export can use manually reassigned files. Strict conversion and revision refuse unverifiable links, including unchanged revision requests. Ambiguous manifest filenames are rejected.
- The working selection applies to this export. [Saved selections](project-files.md) can be reviewed and loaded again by stable item ID. The common Tendering JSON still contains bill fields only. Keep the original in History or download a portable copy to retain source files.

## Evidence

- The language-neutral graphic-matching fixture tests duplicate and missing codes, shared images, repeated references, folder paths, name collisions, reserved sizes and the 64-file cap. D3 independently grouped the target positions.
- The graphic-route fixture transfers the same two image payloads through eleven successive publications spanning the six GAEB and ONLV outputs, CRBX, PDF and Layout, alternating the destination order. Each step compares the exact original bytes and positions. Sharp supplies the print raster and fflate independently extracts the CRBX members. This test transfers graphics onto a chosen target bill. It does not claim that every commercial field survives the chain.
- Browser tests exercise source and destination comparison, search and manual assignment, code matching, removal of supplemental metadata, verified CRBX downloads, transfers from CRBX to GAEB and ONLV, and an independently altered archive with stale links. The stale test verifies raw file recovery, disabled package editing and a new explicit Layout assignment.
- [Mobile checks](test-graphic-matching.mjs) used a 390 by 844 CSS pixel Chrome touch viewport. Matching, reassignment and the applied selection each fit a 356 pixel dialog. [System WebKit checks](verify-assignment-webkit.mjs) exercised four publication targets using an ONLV source.
- The [batch review audit](batch-audit.md) and [CRBX audit](crbx-assignment-audit.md) describe pre-fix findings. See [native exchange checks](native-position-links.md) for native behavior.
