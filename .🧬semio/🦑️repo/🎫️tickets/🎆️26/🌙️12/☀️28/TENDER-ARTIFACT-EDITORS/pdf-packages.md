# PDF packages and invitation printing

Choose PDF under Export and pick an optional bill. The PDF carries the editable Tendering JSON. The optional second file can be GAEB X80, X81, X82 or X83, ÖNORM ONLV request or priced ONLV, SIA CRBX or E1S, Layout, Excel or CSV. The app decodes the bill before packaging and compares currency, tax, net and gross cents, and commercial warnings. The review shows the reopened data. Review text, quantities, units and rounding before issue.

Choosing X83 or an ONLV request as the PDF companion removes structured prices and VAT from the project copy, bill and rendered pages. An unpriced copy can also be requested separately. The saved source keeps its prices. Estimates with unresolved commercial warnings are blocked for invitation publication. Check free text for prices and confidential information. Sharing a project or downloading an original still includes the source data.

The [attachment reader](pdf-files.md) lets a user choose supported embedded files, including those in some third-party PDFs. The viewer can display the original while the user reviews a separate import. A recognized invitation or simplified-estimate flag requires a consistent Tendering source. This checks consistency, not authenticity. A third party can change a PDF, replace attachments or remove flags. The app does not infer a new bill from visible changes to pages.

The package tests use PDF.js to read both files for all eleven companion formats. Tests cover edited price and tax values in a flagged source, invalid flags, nested PDF rejection and commercial notices. Browser checks cover recovery from a third-party PDF, original retention, inspection and reimport of both invitation types. Chrome also printed from the invitation editors and from a priced project with an X83 PDF export dialog open. PDF.js checked the printed sample for the requested item and absence of its price, tax, total and multiplication sign.

See [the exchange audit](pdf-exchange-audit.md), [PDF structure and independent readers](pdf-enclosures.md), [amount precision](precise-pages.md) and [release evidence](verification.md).
