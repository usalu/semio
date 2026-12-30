# Position graphics and supporting documents

## Opening and changing graphics

Open a GAEB XML or ONLV bill and choose **Browse embedded files**. The browser shows the position context and previews the selected file. Search by label or code. Keep the original during import to access its graphics later through History. The editor reads embedded bytes locally. External links and BIM container references are never followed.

Select **Replace graphic** to change an embedded PNG, JPEG or GIF in a separate XML download. Choose a static image of the same type. A linked ONLV graphic can appear on multiple positions, which all use the replacement. Resetting the copy restores the original file. The editor changes the base64 payload and checks the result before enabling the download. It refuses signed XML, unsupported markup inside the payload and oversized data. Image replacement does not edit the text or prices of the saved bill.

## Moving graphics across standards

Use [Match graphics by position code](graphic-matching.md) to review multiple associations together or correct them individually.

In Export, choose X80, X81, X82, X83, ONLV estimate or ONLV request. Expand **Position graphics**. Search by position or title, select a position and add PNG, JPEG or GIF files. The list shows up to 100 matches per search. Choose a different position and use **Assign to selected position** to move an image. Click its filename to preview. **Verified position graphics** shows the exported code and filename retrieved from the written file, including the result of any renumbering.

The embedded file browser also accepts GAEB, ONLV, PDF, illustrated Tender Layout and CRBX sources. Browse the original saved at a selected revision or choose a separate file. Select the entries you need. X31 is available as a source of measurement attachments in this browser. It is not a measurement editor. The saved-file list uses an IndexedDB index over original filenames and revisions so opening the export panel does not load project snapshots.

PDF and CRBX exports can carry supporting documents without a position assignment. The editor checks the bytes after packaging. PDF files may contain the editable Tendering source, one optional machine-readable bill and up to 64 additional documents. Files without an assignment remain separate attachments. Assigned images also appear on [printed detail pages](printed-exchange.md). A CRBX package can also be edited with its dedicated package tools.

## Sharing limits

Use [Save selection locally](project-files.md) to retain files in the browser. The current export includes only explicitly added files. Changing the export format resets the selection. Adding or reassigning an image requires a fresh review for unpriced exports. Removing structured prices does not remove amounts in drawings, documents or text. Check the contents before sending. Saved invitations use [byte integrity checks](issue-integrity.md). Earlier saved invitation records with no hash fail verification.

The cross-format picker accepts up to 64 files and 32 MiB combined, with a 16 MiB ceiling per file. The encoded XML or PDF must fit its own 32 MiB limit, which includes the original tender and any other enclosures. ONLV limits each raster to 64 KiB and each label to 60 characters. Only the tested graphic types and XML placements are supported. The shared Tendering JSON still models bill fields separately from supporting documents. Preserve the original for artwork, vendor markup, external references and other data not represented by the bill.

## Evidence

- [GAEB extraction](gaeb-media.md), [ONLV extraction](onorm-media.md), [GAEB writing](gaeb-graphics.md), [ONLV writing](onorm-graphics.md) and [PDF enclosures](pdf-supporting.md) cover the wire representations and third-party checks.
- [Replacement validation](verify-media-edits.mjs) exchanged PNGs between the GAEB X83 and ONLV fixtures. Libxml2 validated both edits with the publisher schemas. The neutral edit cases verify all other XML content in UTF-8 and UTF-16LE.
- [Exchange validation](verify-transfer.mjs) wrote two graphics from different source standards to two separate positions in all six target profiles. Libxml2 accepted all twelve outputs with and without Semio annotations. The tests compared reopened bills with the corresponding image-free projection and checked the raw graphic bytes and associations.
- PDF.js and fflate independently read the supporting documents. Browser tests transfer a saved CRBX attachment into a PDF, copy an ONLV image back from PDF into CRBX, replace graphics, preview a GIF and issue X83 and ONLV invitations after moving the chosen image. [Mobile check](test-media-browser.mjs) exercised the staged site in a 390 by 844 CSS pixel touch viewport using Chrome on macOS. The picker and export dialogs each measured 356 pixels across with no horizontal scrolling.
