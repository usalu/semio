# GAEB X86 order package

The portable project format stores the current Tender snapshot in `current.tendering` and the supplied X86 transport unchanged in `original.bin`. The original file name comes from the verified contract number. Reopening the original recovers the contract reference, date, and parties through the existing GAEB reader.

The package builder decodes the original transport, verifies that it contains GAEB X86 contract fields, and compares the reopened bill with the supplied project snapshot. The comparison covers project metadata, ordered position identifiers, descriptions, units, quantities, prices, VAT, and commercial notes.

The language-neutral fixture covers the expected portable inventory, order filename, exchange phase, and revised transport. The tests use fflate and fast-xml-parser as independent readers for the archived XML and Node’s Buffer for the UTF-16 transport. The nine order exchange, order package, and portable project tests passed. Strict TypeScript checking of the new files passed.
