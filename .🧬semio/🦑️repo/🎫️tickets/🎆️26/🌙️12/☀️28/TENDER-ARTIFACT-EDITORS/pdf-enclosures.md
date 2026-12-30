# PDF bill enclosures

Tender can include an optional machine-readable bill in the same PDF as its editable `tendering.json`. Enclosed PDFs use a sorted `EmbeddedFiles` name tree and PDF 2.0 catalog-level Associated Files. The native attachment is the source and the second bill is an alternative representation. Both carry MIME types, byte sizes and UTF-16BE filenames with an ASCII fallback. Repeated generation with identical inputs produces identical bytes. Ordinary PDFs retain their existing PDF 1.7 profile.

An unpriced invitation can be generated with or without a second file. It requires zero unit prices and VAT and a tender without commercial warnings. English and German invitations show their own heading and the item quantities and units. The page and layout proof omit amounts, multiplication by prices, VAT, and totals.

The bill stream must contain 1 byte to 32 MiB and its name must be a single safe filename, up to 200 UTF-16 code units. The importer validates the emitted PDF profiles, including attachment references, declared sizes, stream boundaries, and tender warnings, then reads the canonical `tendering.json`. The app's format exporter supplies the alternative bill bytes.

The 12 targeted Node tests and strict TypeScript check passed. The neutral fixture exercises X82, ONLV, CRBX, and Layout names and includes arbitrary binary bytes, a stream-like substring, malformed names, and a tampered length. PDF.js recovered the bytes and compared the page text and drawing operators. For an actual X82 generated from a 42-position tender, strict pypdf 6.21.4 verified both Associated Files, exact Unicode names, MIME types, and unchanged page contents. Poppler extracted both streams byte-for-byte, and all six rendered pages were byte-identical across regular and enclosed files. The installed Poppler CLI displayed replacement characters for the non-BMP emoji in the listing. PDF.js and pypdf decoded the complete name and extraction succeeded in all three tools.

[PDF Association guidance on Associated Files](https://pdfa.org/pdf-2-0-application-note-associated-files/)
