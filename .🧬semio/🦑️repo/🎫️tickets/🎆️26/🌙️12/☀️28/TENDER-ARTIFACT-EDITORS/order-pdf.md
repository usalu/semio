# X86 order PDF publication

The order PDF validates the supplied GAEB X86 against the current Tendering snapshot and prints the localized contract number, date, parties and addresses ahead of the priced bill. Its associated files carry the Tendering JSON as Source and the original X86 as Alternative. The X86 retains its filename derived from the contract number and its original bytes, including any UTF-16 encoding and byte order mark.

The native PDF reader optionally supplies the X86 Alternative to its caller after validating the PDF structure and Tendering snapshot. This lets the caller inspect the retained source even after the bill has changed. An X86 supplied as a Supplement remains available through the general embedded-file reader.

The writer applies the general attachment reader's 16 MiB per-file and 32 MiB PDF limits to order publications.

PDF.js independently verifies the first-page text and both attachments for both locales. The order tests cover mismatched bills, wrong exchange phases, long addresses in the interactive proof and recovery of an Alternative independently from the native bill. The 34 targeted Node tests and a strict TypeScript check passed. The repository wrapper stalled after printing its run IDs, so validation used the native runner and compiler.
