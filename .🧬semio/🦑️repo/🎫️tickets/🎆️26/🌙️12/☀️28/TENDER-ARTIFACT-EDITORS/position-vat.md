# VAT by position

Open the VAT amount in the footer to inspect net, VAT and gross by rate. Choose a section or all positions to preview a change before saving. One Undo reverses the batch. Individual positions also have an optional VAT field. Clearing it inherits the project rate. Entering zero sets an explicit exemption. Changing the project rate leaves explicit rates alone. The native grid supports entering or clearing a rate on a position.

The model calculates each line amount in cents, adds the amounts that share a rate and rounds VAT once on each resulting net amount. The fixture in `🧪️tests/position-vat.json` has the following expected output.

| VAT | Net EUR | VAT EUR | Gross EUR |
| ---: | ---: | ---: | ---: |
| 20% | 4.01 | 0.80 | 4.81 |
| 5% | 20.12 | 1.01 | 21.13 |
| 0% | 3.00 | 0.00 | 3.00 |
| Total | 27.13 | 1.81 | 28.94 |

The schema, native model and browser use the same fixture. Ajv checked its schema and Decimal.js independently recomputed the buckets. Reconciliation tests cover one person clearing a rate while another changes quantity. The mobile Chrome check at 390 × 844 applied a section exemption, undid it, cleared a position override, reloaded and applied an explicit zero. The first desktop Undo check sampled the previous amount before asynchronous storage completed. The browser test now waits for the expected amount.

All 81 two-step exchanges among Tendering JSON, GAEB X80, X81, X82, ÖNORM ONLV estimates, PDF, Layout, CSV and XLSX reopened with the same fixture. Additional checks exercise an unused project rate and explicit rates equal to the project default. The PDF proof includes the four totals above. Layout includes individual position rates and a story for each rate allocation. A change to the number of rate rows requires a fresh Layout export.

See the [GAEB schema and native checks](gaeb-vat.md), [ÖNORM schema and native checks](onorm-vat.md) and [Excel recalculation checks](spreadsheet-vat.md). The complete strict TypeScript check covering the app, worker, GAEB, ONLV, pages and SIA attachments passed with the project settings.

The priced XML profiles require verifiable rate assignments. Their native values convey effective rates. When the XML representation cannot distinguish an explicit default or an unused project rate, Tender adds optional metadata for that distinction. Other software can discard it. Editing retained mixed-rate XML requires a canonical Tender export. For other originals keep the original and export an edited copy. Invitations remove position pricing and VAT. Each SIA file supports a single effective rate. The browser can exchange [separate CRBX files by rate](sia-set-release.md) together in one checked package. The [bid transfer checks](bid-vat.md) cover mixed rates in X84 and ONLV offers. Unsupported commercial terms remain available for source review in the covered profiles. No general tax or standards certification is implied.

The release run passed 480 Node tests, five route checks, 26 native host tests and 50 standalone artifact tests. Chrome, WebKit, Firefox and the Chrome-to-Firefox run passed. An initial Firefox run clicked the X80 omit-prices control while the preview was being updated. The test now waits for the initial preview before interacting with that control. Firefox passed the full rerun. Chrome and WebKit used the same staged app files. The [release record](verification.md) includes timings and hashes.
