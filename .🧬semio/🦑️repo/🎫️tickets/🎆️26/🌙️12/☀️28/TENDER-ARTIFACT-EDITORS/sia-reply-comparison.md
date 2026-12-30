# Separate supplier responses by VAT rate

In Bids, choose a saved Swiss set invitation or use the current CHF bill. Select Separate Swiss replies. Enter the supplier name and select one CRBX or supported E1S or 01S record stream per VAT group. Use files from one supplier. The bidder name is a local label. Tender does not authenticate the supplier.

Tender verifies all requested rates before adding one row to the ranking. A missing, swapped, unpriced or incompatible component prevents the whole reply from entering the comparison. Errors identify the file and rate for a failed position check. The form keeps the selected files for correction. The close button cancels file reading and worker validation. The app checks the project and revision again before accepting the result.

The comparison offers a single .bid.zip download and individual original files. The archive is a Semio container described by [its schema](../../../../../../../✏️s/🔌️plugins/📑️tender/formats/sia-replies.schema.json). Open it to inspect and extract files, or add it via Bids to check prices. Comparison storage is local. When applying the bid, select original retention to keep this archive in project history. Downloading a project does not automatically include all saved comparisons.

## Limits

The original request and each response must have matching standard records. The supported 01S extension does not convert other dialects to IfA18. Tender requires explicit prices, including explicit zeroes. It permits up to 64 rates. The original bundle, expanded outer members, and combined uncompressed component data each have a 32 MiB limit. Prices and VAT are verified against the request. Unrelated attachments are retained without validating their content. See [matching](sia-reply-matching.md), [archive behavior](sia-reply-archive.md) and the [initial integration audit](reply-parts-review.md).

## Verification

- Strict TypeScript, 593 automated checks and five dev route checks passed. The archive tests use fflate and Ajv independently. The matching tests include two otherwise identical position schedules with swapped rates and a compressed archive whose expanded components together exceed the size limit.
- Chrome verified a rejected swap, correction without reselecting all files, mixed E1S and CRBX input, ranking alongside a complete Swiss set, original retrieval after reload, bid application and byte-identical download from history. The tests include mobile width and accessibility checks. Firefox and system WebKit created a request, grouped two identically named replies, extracted a component and reached price review.
- A separate 10,000-position run with three rates produced a 5,273,352-byte archive. Local Node assembly and verification took 943 and 917 milliseconds in two runs. Python checked all three originals byte for byte and wrote an independent compressed ZIP in reverse member order. Tender recovered the same bill and gross amount from that ZIP. With the network offline, Chrome loaded the schema, opened the independently produced archive at a 390-pixel viewport and retrieved all three original files byte for byte.
- Scripts include verify-parts-scale.mjs, verify-parts-zip.py, verify-parts-offline.mjs and the Firefox and WebKit verify-parts scripts. Verification ran on macOS with the native fallback after the installed repo MCP failed to start. A locally rebuilt repo binary supplied MCP access for the goal resource and ticket closure.
