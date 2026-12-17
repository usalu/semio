# Reserved Paste Stored Literal Values

The staged occupied-cell path now reads the stored fixed value from the authenticated worksheet root and physical cell path already selected by the clipboard route. It reuses the bounded literal cursor and binds the result to the original worksheet root, namespace, Source issuer, packet coordinator and route episode. The prepared scalar replacement can compare against this fixed witness without reconstructing an address or projecting a second workbook.

The shared literal reader now treats a missing numeric value and an explicit empty value as Empty. A present whitespace-only value follows the malformed or unsupported path. Numeric whitespace is trimmed incrementally, allowing long surrounding whitespace around a short numeric value. Boolean recognition streams Text and CDATA together without depending on the numeric buffer. It preserves case-insensitive true, exact 1, and false for other lexical values. Formulas and values requiring general projection return separate outcomes.

## Evidence

- `20261213T053833688Z-32029-b7o753` passed three direct Rust laws using the exact staged reader and real SpreadsheetML qualified-name implementation. They cover empty versus whitespace, signed zero, subnormal numbers, split Text/CDATA, a foreign namespace before the valid child, refusal of an unbound child prefix, long Boolean whitespace, formula detection and refusal of a changed packet episode or coordinator.
- `20261213T053624503Z-30586-cgbag2` independently passed 16 language-neutral literal cases with lxml. Numeric values were checked by binary64 bits, including signed zero. The test corpus is `reference-literal-cases.tsv`; the ticket-local oracle is `literal-value-xml-oracle.py`.
- `20261213T053740974Z-31459-upq35o` passed 16 joined Rust fixture cases, now reading the stored numeric XML value before deciding the occupied replacement. It includes the earlier modeled append and handoff settlement failures. The packet discovery and real Store scheduler remain modeled.
- `20261213T053841335Z-32209-ghf5rk` passed the 16-case joined donation fixture, exercising one-use issuance for the exact emptied scalar slot. The production packet owner's close method still needs its separate real runtime test.

The shared reader fix, native law and language-neutral case file were applied only to the existing isolated FE overlay. Their source digests and preimages are in `🗑️generated/occupied-literal/overlay-sources.json`. The Store-bound value reader and its integration with the prepared actor are staged in the ticket. No live shared product files were changed.

## Remaining integration

The fixed decoder covers Empty, Boolean and finite numeric values with up to 64 bytes after trimming. Longer significant lexemes and non-finite numeric values still require general decoding. Errors preserve exact text through the general path, and strings, shared strings and formulas need their corresponding retained projections. Fixed-value evidence alone does not establish that the destination lies outside an array or shared-formula group. The route must run that membership check before authorizing an ordinary scalar write.

The editor still needs its real dispatcher, settlement and canceled-owner wiring, plus separately metered evaluation and atomic Store publication. Managed native and browser acceptance remain outstanding.
