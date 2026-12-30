# Accessible text layer selection and row budget

The editor and reader previously built a full page sheet before deciding whether a selection announcement was needed. The selection-report function now constructs the sheet only for a decoded, non-collapsed range whose first page exists. The active text tool retains its localized empty announcement. Copy and actual range reporting still use the same selected text.

The 103-node body budget now includes the body root and optional live announcement. The row planner keeps the largest complete prefix that leaves room for the omission notice, preserving each object and its follow-link control as a pair. It resolves links only in that prefix and the first rejected group. The page-object visibility pass still visits every object, which is needed for the exact omitted count.

The [neutral fixture](pdf-text-layer-bounds.json) has nine row-boundary cases and six selection cases, all matched by the [independent SQLite oracle](pdf-text-layer-bounds-oracle.py). Pinned Rust accepted the exact two mounted function bodies with their dependency ports and zero code generation. The five edited production or native test roots checked by the parser passed. A native UI regression covers a dense annotation page with and without a text announcement, in both languages. The full crate and browser tests remain queued behind build admission.

## Selected text retained by the live region

The report previously joined all selected pages, counted characters in the result and formatted the entire selection a second time before the window clipped it. Report generation now retains a 512-byte UTF-8 prefix while counting the same selected characters and inter-page separators. The existing final clipping still applies after the localized header. Clipboard copy joins the same page stream into its result and releases individual page strings as it goes. Report layout still traverses selected pages to calculate the exact character count.

Seven [portable cases](pdf-selection-preview-cases.json) match Python clipping and independent SQLite character counts, including the multibyte boundary, empty pages and both localized headers. The mounted text-layer, selection iterator and report bodies type-check with pinned zero-codegen Rust. The native regression parses and still needs the actual build test run.
