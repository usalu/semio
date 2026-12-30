# X86 orders in PDF and Layout

Generate the X86 preview in the order editor. Choose **Preview PDF** or **Preview Layout** to open the corresponding pages. Review the printed order number, date, parties, addresses, positions, price and VAT totals, then download the displayed format. Both outputs include the full priced order, including any supplementary terms in a retained X86. They are unsuitable for unpriced invitations. Header-only orders have no bill to publish.

Importing the publication recovers the enclosed order separately from the visible pages. For a matching bill, the application shows its contract details and offers the appropriate order editor. The original XML is available for download. Select **Keep the original in History** to revisit the complete publication after reload. X86 terms which cannot be regenerated stay in the original. The field revision workflow applies edits to the actual XML inside the publication.

[PDF](order-pdf.md) embeds the unmodified order as an Alternative alongside the Tendering source. As for ordinary Tender PDFs, external page edits are independent of these attachments. [Layout](order-layout.md) stores the XML in a versioned data field and locks the contract summary and bill. An edited Layout cannot silently revise a contract. The user can inspect or retrieve the separately validated original X86 if its visible text has changed. Ordinary standalone bill Layouts remain editable. In portable projects containing a historical PDF or Layout, a different current bill prevents the application from attaching old order details to it.

## Evidence

- [Offline mobile Chrome](verify-published-orders.mjs) exercised three orders with bills and one without. It exported, previewed, reopened and recovered all six publications. Revising a city retained the extra acceptance term in both formats. The [GAEB schema check](verify-order-copies.py) accepted the three orders and three plain X86 copies.
- [Cross-publication checks](verify-order-pages.mjs) opened each exported PDF with PDF.js and each Layout as native JSON, compared embedded bytes, then published each bill in the other format and compared the source and document. [Firefox](verify-order-firefox.mjs) and [system WebKit](verify-order-webkit.mjs) separately exercised both previews, downloads, reimports and byte recovery. Chrome ran the accessibility checks on both previews.
- [Portable history](verify-published-history.mjs) tested matching and historical bills, explicit retention, reload, opening from History and editing the recovered contract. [The large-document browser check](verify-order-cancel.mjs) canceled a Layout in progress, inspected the last PDF page and confirmed that changing the order number invalidated the previous download.
- The initial 10,000-position Layout exceeded 32 MiB with an individual frame for every contracted value. The contract now uses a locked multiline story and an amount for each position. The following measurements are local Node runs on macOS, with generated preview data included and millisecond values rounded. The same 3,690,875-byte order and all bill fields were recovered from both outputs.

| Format | Pages | File bytes | Generate and preview ms | Read and compare ms |
| --- | ---: | ---: | ---: | ---: |
| PDF | 1,213 | 7,815,390 | 334 | 271 |
| Layout | 1,112 | 14,649,564 | 1,166 | 564 |

The limits on source attachments and final file sizes still apply. The test does not establish a fixed maximum number of positions. Long descriptions or complex markup can exhaust the size allowance sooner. Published copies depend on applications retaining their associated files or Layout data fields. This is a local browser workflow and has not been certified by third parties.

