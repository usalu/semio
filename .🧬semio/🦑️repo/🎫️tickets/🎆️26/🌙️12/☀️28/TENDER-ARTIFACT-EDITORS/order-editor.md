# GAEB X86 order editor

The order editor collects the contract number, contract date, and both party addresses. It uses the project client as the read-only owner name and links to Project details if that name is missing. Imported order details and verified bidder names can prefill the form. The parties’ names allow the three spaces that separate four 40-character lines when X86 data is read. The codec enforces individual line lengths.

The preview shows the project, bill number and positions, order metadata, addresses, and exact net, VAT by rate, and gross totals. Editing or canceling aborts active generation and invalidates the previous result. Successful validation exposes a read-only XML preview and explicit copy and download actions. The form describes the local download in English and German.

The language-neutral fixture records inputs, expected totals, and interaction states. The fixture totals match decimal.js, and the completed order can be written and read through the GAEB codec. Isolated strict TypeScript checking passed. Playwright with Chromium exercised read-only and prefilled fields, the missing-client state, both locales, mobile width, field validation and focus, progress, cancellation, failure, stale results during edits, XML preview, clipboard fallback, explicit download, and abort on close.
