# Commercial reports in PDF and Layout

From Import, inspect commercial terms for a GAEB, ÖNORM or SIA source. The same action is available on import previews, rejected supported bills, stored originals and supported PDF members. Select PDF or Layout to review all fields. The active search and filters only change the on-screen list. Back to fields cancels preparation and restores the filtered view.

The exported report preserves the stated figures and the complete original file, including its attachments. Check that the entire file can be shared before distributing the report. The download becomes available after Tender recovers the source from the generated file and compares its name, size and every byte with the input. The preview labels limited projections. No tax, unit price, currency default or missing total from the editable projection is presented as an explicit XML source value. For GAEB, the project currency is used when the award carries none. SIA uses the CHF profile.

On reopening a PDF, use the commercial review button next to the selected attachment. On reopening a report Layout, inspect the attached original. Changing Layout stories changes presentation only. The checksum verifies the embedded file against the stored digest. It does not authenticate the author or certify that edited pages match the source.

See the [PDF implementation](source-pdf.md), [native Layout model](source-layout.md) and [independent publication checks](source-publications.md). A commercial PDF accepts one original up to 16 MiB. Both complete outputs must fit the 32 MiB import limit. Layout includes base64 data and page records, so the maximum original size depends on the report. PDF previews are bounded to 16,000 pages and 32 MiB with one page rendered at a time. A document can still exceed these limits.

## Volume and interaction checks

The 10,000-position GAEB X82 exercise produced 40,003 fields. The first PDF exceeded the former 1,000-page viewer limit. A separate 1,600-page regression opens the last page and verifies its text. The initial Layout exceeded 32 MiB. For reports above 8,000 fields, Tender now groups adjacent entries for the same position in blocks of up to twelve lines, with separate columns for field labels and values. Long individual fields can continue across pages. A source price test compares all 10,000 visible prices with the corresponding XML entries parsed by fast-xml-parser. The native Layout parser accepted the 1,112-page result.

Run bench-terms.mjs from the Tender plugin to measure parsing, searching and printing. On this Mac one Node sample took 137 ms to parse, 11 ms to index, 2 ms to search, 387 ms to produce the PDF and 723 ms to prepare and verify Layout. These figures are local observations, with different work in each measurement.

With ROOT and T set to the workspace and ticket, run make-commercial-sia-example.py, then test-terms-publications.mjs, test-terms-cancel.mjs and test-terms-history.mjs against the sibling site. Chrome at a simulated 390 × 844 viewport displayed PDF and Layout previews for X84, ONLV, E1S and CRBX, exported both formats plus Excel, and retained filters. The large-file run cancelled both previews, reopened them, navigated to the last Layout page and recovered the original X82 byte for byte from the downloaded Layout. Its English PDF was 14,554,014 bytes and its Layout 21,585,566 bytes.

## Browser evidence

Chrome and Firefox completed the large touch-viewport cancellation, export and recovery exercise. The separate 1,600-page PDF renderer test passed in both. The full Playwright WebKit application run completed, including report previews, filtering and reopening both formats. Additional Playwright WebKit launches for the dedicated renderer test and the large exercise stalled before page creation. The WebKit web process was waiting for its networking process during initialization. Those additional runs did not exercise the application.

Run verify-commercial-webkit.mjs on macOS to exercise the staged renderer through a system WKWebView with a nonpersistent store and the application event loop. Earlier probes using only the foundation run loop could open the file but did not complete drawing. The final probe loaded the 14,604,538-byte German X82 report and verified a 528 by 748 canvas and the final position text on page 1,905. This is a targeted renderer check. The separate large WebKit interaction sequence remains unverified.
