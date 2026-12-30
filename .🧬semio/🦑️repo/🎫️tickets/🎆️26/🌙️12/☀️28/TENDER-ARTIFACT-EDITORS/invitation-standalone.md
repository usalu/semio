# Standalone invitation exchange

## Choosing a file

For an editable native invitation, choose Tendering and remove unit prices and VAT. A file with `unpriced: true` contains zero in numeric price fields and project VAT, no per-position VAT override and no commercial warnings. Removing the field makes an all-zero file a priced estimate. The browser's **Start pricing** command makes that transition explicitly. For a GAEB X83 or ÖNORM request it switches to the corresponding estimate editor. Updating a retained request cannot silently discard the new pricing mode. Export a fresh bill instead.

For a spreadsheet reply, send [Excel](invitation-workbook.md) or [CSV](invitation-csv.md). Leave all prices and tax blank to keep the invitation. Enter a price on every item for a reply. Explicit zero means the work is offered at no charge. Tender rejects a partially filled price column.

PDF, Layout and the ZIP's current.tendering each carry the marker inside the editable document. The reader also checks its agreement with the enclosing publication. This changes the invitation file contract. A previously exported unmarked bill cannot reliably communicate its original intent.

## Evidence

- The shared invitation JSON fixture covers the marked and unmarked documents and eight invalid variants. Ajv, GraphQL and protobufjs check the native descriptor. [Rust checks](invitation-native.md) cover the model, editor, preview, bid application and native format projections.
- [Browser codec matrix](verify-invitation-matrix.mjs) verified 64 ordered pairs in English and another 64 in German using one CHF bill with section hierarchy, descriptions and fractional quantities. Each pair reopened the file and compared the entire unpriced bill and invitation status. The eight formats were Tendering JSON, CSV, Excel, Layout, PDF, GAEB X83, ÖNORM ONLV request and Swiss CRBX with its Tendering companion.
- [Cross-implementation driver](verify-invitation-wire.mjs) and [native probe](verify-invitation-wire.rs) exchanged a separate marked fixture from the TypeScript writer through the Rust reader and writer, then back to the TypeScript reader. X83, ONLV and CRBX each restored the expected document and status. Native libraries were built from the three artifact manifests with Cargo's locked dependency resolution and the same ticket target used by the standalone tests.
- The wire check used fflate to rewrite G6 records in the Swiss archive while leaving the companion unchanged. Both implementations read the same externally modified bytes. Explicit zero prices on A and F records and a positive A price switched the bill to priced while retaining the positions.
- [Independent PDF.js check](verify-invitation-pdf.mjs) opened Layout, Excel, CSV and Swiss CRBX bills in English and German PDF invitations. It compared each bill against the embedded JSON and checked the visible heading and absence of printed price calculations.
- [Offline mobile Chrome](verify-invitations.mjs) tested six file types with and without the marker. [Request phase checks](verify-invitation-phases.mjs) exercised real downloads, pricing transitions and safeguards for retained XML. [Firefox and system WebKit](verify-invitation-engines.mjs) exercised the six import paths for JSON, CSV, Excel, CRBX, X83 and ONLV, then backed up and reopened an invitation and checked PDF defaults.

## Limits

Swiss raw E1S and standard-only CRBX omit the native companion. An all-zero bill alone cannot prove invitation intent. Optional GAEB X80 and X81 price omission is distinct from an X83 invitation. A Swiss multi-rate request that retains VAT allocations uses its separate issue workflow. The new status checks cover the listed profiles. They do not prove lossless conversion of arbitrary schedules, commercial terms, attachments or every vendor extension. Free text and supplementary documents should be reviewed before distribution.
