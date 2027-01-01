# XLSX: the two unsent texts of g1-m08, read against live line by line

Condition (b) of the coordinating session, 1 January, 02:25. Stage: `xlsx-retained-source-of-m08-stage`, 2 files, e75924b0f4914739… Read, not run.

**1. 🧵️retained-source/🦀️.rs (30441972 over 1b59404c):** one change, the name `native_source` leaves the list of re-exports in line 32. No program on live uses that name; two test files do (candidate-source.rs, worksheet-slot.rs). They do not compile on live either way.

**2. 🧵️retained-source/reference-literal.rs (67890e92 over 27f58752):**
- New: `advance_with_epoch`, public, with the signature that live's caller (numeric-reference-lookup.rs:138) and live's own test (workbook-roster-law.rs:66) use.
- `advance` and `advance_in` stay and now call the same code without an epoch.
- Cells of type `d` (a date as text) had kind 3, "not supported", at once. They now have kind 4:
  - WITHOUT an epoch: the end is the same, `Unsupported`. It takes a few more steps, because the text is read first.
  - WITH an epoch: the date becomes its number in the workbook's calendar, 1900 or 1904, by `parse_xlsx_iso_date` and `serial`, both on live already. A text that is no such date, or longer than 64 bytes, stays `Unsupported`.
- All other kinds (numbers, errors, booleans, empty cells, formulas) are unchanged.

**What changes for somebody using it:** a formula that refers to a date cell stored as text gets a number where the caller knows the workbook's calendar; before (if live compiled) it would have been refused. That is what the author's comment says ("Decodes using an authenticated workbook epoch when one is available"), and what live's caller and test ask for. I found no change beyond it.

**3. 🎮️commands/workbook.rs of g1-m08 (473505b9) is NOT needed and must not come along.** It has nothing to do with the two: it lacks things live has (the protected workbook structure, freezing and unfreezing panes) and uses other import paths. Live's text would lose by it.

**Callers on live without an epoch:** 📚️workbook-source/insertion-lookup.rs calls `advance_in` and so stays as it is.
