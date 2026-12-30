# Separate SIA quotation matching

The matcher verifies the retained SIA request set against the unpriced source tender. If there is no retained set, it generates the same request set from the source tender. Each selected VAT rate must occur once, and the reply's wire VAT must equal the corresponding request rate. The existing Swiss quotation verifier checks the issued wire records and requires an explicit unit price for each position, including zero. The matcher applies the verified unit prices by original item ID.

The JSON fixture covers distinct source items whose wire positions are identical across two VAT rates. The tests use fflate to extract independently edited E1S and 01S streams and package a CRBX quotation. They check successful transfer, arbitrary file order, retained and synthetic requests, missing or duplicate rates, swapped replies with identical positions, changed VAT, changed quantity, implicit prices and unrelated retained requests.

The separate reply, full SIA set and single SIA quotation suites passed all 14 tests.
