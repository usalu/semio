# TEXT formatting

`text-format-cases.json` and its schema define canonical, locale-independent formula results. The ticket `text-format-oracle.py` calculated all ten cases using LibreOffice and confirmed the expected values (run 20261221T045152916Z-97259-ry1nri). A standalone Rust compilation and numerical/calendar probe passed (runs 20261221T045353998Z-6277-zp2txf and 20261221T045400650Z-6794-06ff0j); its calendar stub does not establish full model integration. The formula integration test reads the same fixture and remains pending the native calculation build.

The common model grammar supports bounded numeric and calendar formats with invariant English separators, optional decimal digits, grouping, zero padding, percentages, quoted/escaped literals and up to three numeric sections. It uses the workbook date epoch. The existing numeric display delegates to the common grammar and localizes separators. Unsupported formats deliberately preserve the old cached formula result through the existing unsupported outcome; this is a bounded implementation, not complete SpreadsheetML formatting.

The XLSX pane remains queued at generated staging; the browser scenario has not been run.

`FIXED` has its own language-neutral fixture and schema. LibreOffice verified eight cases, including omitted arguments, grouping, and rounding left of the decimal (run 20261221T045614776Z-16094-z4lo3e). The evaluator reuses the same canonical formatter and the calculator rounding rule; native integration remains pending. `DOLLAR` was excluded because currency ownership is not established.

A standalone Rust harness compiled the actual evaluator module and canonical grammar and passed both TEXT and FIXED tests (20261221T045749176Z-22816-8vg22g). Its workbook and rounding interfaces are stubs, so full native integration remains necessary.
