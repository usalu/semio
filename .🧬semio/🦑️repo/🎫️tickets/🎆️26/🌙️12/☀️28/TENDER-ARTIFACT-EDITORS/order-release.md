# GAEB X86 order exchange

## Using the browser editor

Open Export and choose GAEB X86 order. Alternatively, choose Prepare X86 next to a verified bid to use its prices and prefill the bidder name where supplied. Tender verifies the bid again before showing it. This action leaves the estimate unchanged. Review the client and contractor addresses, contract number, contract date, net amounts, tax groups and gross total. Generate the preview and download the checked XML. No order is transmitted.

Open a generated X86 to edit its order fields directly or import its bill. Retain the original in History to recover the contract later. After changing quantities or prices in the grid, use Prepare X86 with current bill on the original history entry. Reuse requires the same client, tender number and currency and a reproducible source profile. A contract without a bill opens in a separate form without a price summary.

For supported external orders, Edit original X86 fields changes existing scalar contract and address values while preserving other original XML. The editor rejects changes that would require rewriting an ambiguous name or altering a signed document. See [the source preservation checks](x86-revision.md), [order codec](GAEB-X86.md), [browser controls](order-editor.md) and [initial review](x86-review.md).

## Verification

The [GAEB download catalogue](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/) publishes the [3.4 bill-of-quantities package, 2026-09](https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip). Libxml2 validated fourteen test outputs against its X86 schema and library. These include mixed rates, inherited rates, ordinary prices, orders without a bill, source-preserving changes, supplemental data and downloads from offline Chrome.

The full Chrome suite verified generation, disabled downloads after edits, bid preparation, loading from history, price refresh, undo, original recovery and exact preservation of an extra acceptance term. The focused WebKit and Firefox checks each generated an X86 and reopened its contract fields. Offline Chrome at a 390-pixel viewport changed a contractor city in four orders and exported them for schema validation.

The test suite passed 607 checks plus five dev route checks. It includes independent XML parsing and schema fixtures. The X86 bill passed through Tendering, X82, ÖNORM, PDF, Layout, Excel, CSV and Swiss sets. Recreating the order supplied its contract metadata separately. A local Node probe generated and checked 10,000 mixed-rate positions in 1,804 ms and reopened the 3,690,875-byte XML in 822 ms. All rows and amounts matched. Scripts include verify-x86.mjs, verify-order-offline.mjs and the Firefox and WebKit verify-order scripts.

## Boundaries

The order workflow is in the browser build. Other bill formats carry the bill, and generally omit X86 contract fields. Keep the original file or a portable project containing it. Edits to order fields require the supported DA86 3.4 structure and complete contract and address fields. Unpriced bills, unresolved financial terms, discounts, inconsistent totals and ambiguous edits can prevent order processing. Runtime checks cover this profile. Schema validation was performed independently on the test documents. Broader vendor interoperability, certification and native desktop parity remain open. Testing ran on macOS using local tools after repository infrastructure errors.
