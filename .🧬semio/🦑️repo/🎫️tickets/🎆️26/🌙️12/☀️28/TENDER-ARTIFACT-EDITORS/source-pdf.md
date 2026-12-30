# Commercial source review PDF

The export prints the project title, source format and review notice on A4 sheets. It preserves the statement’s text values and wraps long terms over multiple sheets, with headings and page numbers on the table pages. It supports the existing English and German statement labels.

The PDF 2.0 catalog associates one Source attachment. The attachment keeps the original filename and exact bytes, including names with accents and parentheses. The PDF has no editable Tendering document and carries no calculated tax or totals. Existing PDF file extraction recovers the original for read-only inspection. The attachment limit is 16 MiB and the finished PDF limit is 32 MiB to match the recovery path.

The neutral fixture uses a mixed-rate X84 bid with 86 short comments and a long source term to exercise page breaks and repeated headings. PDF.js independently parsed the A4 dimensions, visible values, text bounds, page numbering and complete source bytes in both locales. Poppler rendered the German fixture and confirmed ten A4 pages in the PDF 2.0 output. Visual inspection covered the title, wrapped labels, table alignment and the start of the multi-page term. The focused run passed 37 publication, Layout and PDF tests. Scoped strict TypeScript checking passed.
