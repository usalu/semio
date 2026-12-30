# Unpriced publication checks

The browser distinguishes an invitation from work offered for zero. PDF, [Layout](invitation-layout.md) and [Excel](invitation-workbook.md) carry explicit markers. The publication checks reopen each file before download. They also check the status of Layout and Excel bills inside a PDF. Free text and user-supplied attachments still require human review before distribution.

The project stores this choice with its local event history, conflicts and checkpoints. The browser hides the amount and unit price columns’ values on imported invitations. Choose **Start pricing** to show the zero values as prices. Undo restores the invitation. Adding an actual price or VAT also starts pricing. A marked Excel reply containing prices for every position counts as a priced bill even when all entries are zero.

## Evidence

- The language-neutral invitation status fixture checks both cases in each format. The initial test failed before the model recorded status.
- [Offline mobile Chrome](verify-invitations.mjs) opened each format as both a zero-priced estimate and an invitation in German. It checked the embedded PDF project, separate local projects, preview, export defaults, starting pricing, undo and entering an amount. Fifty-one quantity edits and a reload tested recovery across the fiftieth revision.
- [PDF.js](verify-invitation-pdf.mjs) independently checked both languages and both enclosure types. It extracted the first page and the embedded bills. The test checked the heading, absence of printed price calculations and VAT labels, matching editable data and invitation status.
- The [Excel check](verify-spreadsheet-invitation.py) exercises independent openpyxl resaving and supplier replies.

## Boundaries

[Standalone Tendering and CSV](invitation-standalone.md) and [portable projects and peer review](invitation-transfer.md) preserve invitation intent. PDF, Layout and project ZIPs include a marked Tendering document. Imported X83 and ÖNORM requests carry the marker when they have no prices, VAT overrides or commercial warnings. An all-zero estimate stays an estimate. Raw Swiss E1S and CRBX without the native companion have no equivalent marker.
