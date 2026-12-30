# Native authoring and paired-file import

The [native editor audit](desktop-audit-current.md) identified workflows that needed direct commands. All twelve native editor profiles now expose the following commands in English and German. The same validated operations run through the retained artifact job and issue at most one document replacement. The command has to run against the current snapshot.

| Command | Use |
| --- | --- |
| Edit project details | Change a project name, bill number, client, ISO date, currency or VAT rate. Changing the currency leaves the numerical prices intact. |
| Insert section | Supply a unique code and title. Enter the code of the row to insert before, or leave it empty to append. |
| Insert position | Supply a unique code and title. Optional unit, quantity and unit price accept decimal input with a comma or a point. Empty numerical fields start at zero. |
| Move position or section | Move a row or an entire section before the given code or to the end. Nested sections follow their parent. This preserves existing codes. |
| Remove position or empty section | Supply the exact current title as confirmation. Empty a section before deleting it. |

Set a code through the Positions table before addressing a blank or duplicated code. Changing a price or VAT from zero starts pricing an invitation. Preserving the original invitation and exporting a priced copy separately keeps the request and its reply distinct. The existing per-cell, source and native artifact limits are unchanged.

## Independent checks

All 42 native Hub tests passed with the refreshed descriptor. The catalog reported a fresh receipt, no changes and 74 existing diagnostics. The [language-neutral example](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-authoring.json) starts with an empty document. It sets six project fields, adds and reorders sections and positions, removes a sample and rejects duplicate codes, invalid dates, unknown targets, nonempty section deletion and incorrect titles. [Independent verification](verify-authoring.mjs) checked the actual Rust result through the browser decoder and Decimal.js. The project net was CHF 50.00, VAT CHF 4.05 and total CHF 54.05.

Tendering, GAEB X80 to X82, ÖNORM ONLV, SIA CRBX, PDF, Layout, XLSX and CSV recovered this example exactly. Raw E1S used Swiss reserve numbers, normalized the unit, inserted a heading and omitted the client. The position texts, quantities, prices and gross total survived. Use CRBX for the complete editable copy. These results concern this example and the tested profiles.

## Opening the invitation and bid together

The Pages file picker, drop target and installed application launch handler recognize one X83 and one X85 in either order. For XML and GAEB filenames, Tender detects the phase from the namespace in a worker. The editor checks both documents before showing the offer. A wrong invitation leaves a prompt to choose another. Other multi-file selections are rejected in full. Single-document import and the existing [paired package](reference.md) continue to work separately.

The [Chrome selection test](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/reference-selection.mjs) covers both orders, a wrong project and retry, mixed selections, drag and drop and a simulated OS launch. The [Firefox and system WebKit check](verify-selection.mjs) used native X83 and X85 from the Rust workflow. It checked the bidder, filtering to the modified position, both file orders and rejection of duplicate proposals against the staged files. Chrome also passed the offline subpath launch and the full reference publication workflow in English and German. The installed OS association itself was not exercised.

## Cross-format publication

The [publication check](verify-native-publications.mjs) opened 11 documents emitted by Rust. For each file it generated a PDF and a Layout artifact in English and German and decoded both outputs. All 44 checks passed. PDF.js independently parsed the PDFs. The suite caught a missing confirmation marker after opening the X87 enclosure. [Regression coverage](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/confirmation-publication.test.ts) checks that the original confirmation is still recognized after publication.

## Matched X84 prices

Select the original X83 invitation with a single X84 in the file picker, drop target or installed file handler. The worker reads both namespaces, rejects conflicting project names and validates the bid against the invitation. The [paired-file example](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/gaeb-selection.json) has CHF 310 net and CHF 334.56 gross. The test checks the quoted prices independently with fast-xml-parser, exercises both orders and rejects another project's bid, a mismatched tender number and a changed price inconsistent with the quoted total. The review shows the bidder, source filenames and priced positions. With local storage available, opening creates a separate project. The two originals are saved as supporting files only on explicit selection. Single X84 import against the active project and the comparison workflow retain their own matching rules.
