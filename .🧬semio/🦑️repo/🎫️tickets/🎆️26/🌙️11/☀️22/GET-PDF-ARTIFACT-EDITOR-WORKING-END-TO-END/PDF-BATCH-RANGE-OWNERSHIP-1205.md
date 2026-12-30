# Bounded expansion for overlapping page edit ranges

Positional batch edits now validate and sort their source spans before expanding selected page indices. The formatter only appends indices after the preceding range, so repeated or overlapping spans are expanded once. Both ordered and batch reads use the same validation for bounds, syntax and empty selections. Ordered consumers such as Extract and Merge keep their original sequence and multiplicity.

The mounted-source check failed on the previous batch route and passed after the change. The JavaScript and independent SQLite controls cover authored order, repeats, overlaps, whitespace and whole-action refusal. A stress model for 1,000 identical ranges produces 10,000 selected indices once. Pinned Rust accepts the shared parser and the mounted thumbnail parser round-trip under no-codegen. Native action, Save and browser tests remain pending.

The change bounds expansion by the count of distinct pages in an edit. It does not replace the capped tile action payload with an owned selection or rebase positional IDs after a structural change. [Thumbnail controls](PDF-THUMBNAIL-RANGE-BUDGET-1144.md) · [Structural ownership audit](PDF-PAGE-SELECTION-PUBLICATION-SEAM-1204.md)
