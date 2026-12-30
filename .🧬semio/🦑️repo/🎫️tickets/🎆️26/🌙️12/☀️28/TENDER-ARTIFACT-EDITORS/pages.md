# Editable Layout and PDF exchange

Layout exports a native snapshot with individually editable text stories for the project title, reference, client and date. Each tender position has stories for its code, title and description. Priced positions also expose their quantity, unit and unit price. Long stories use linked text frames across pages. Calculated amounts and labels are locked. The importer accepts either a decimal point or decimal comma in numeric stories and recalculates totals using the tender model.

The importer regenerates the expected Layout structure from the embedded source and compares it with the edited snapshot. It accepts changes to the supported text stories and validates the resulting tender. It refuses additions or removals, changes to placement or styles, edits to calculated text, duplicate stories and malformed values. This avoids silently discarding Layout changes that cannot be represented in a tender. The export includes an explicit locale field so that the importer can check generated labels.

PDF output uses wider wrapping space for long labels, approximate glyph widths for line breaks, larger project titles and right-aligned amounts. The PDF contains an attached native tender JSON document. Import recovers that attachment. PDF markup and direct visible text changes do not become tender edits. The built-in PDF writer uses WinAnsi fonts. Use browser print for content outside that character repertoire.

## Verification

- Five automated checks cover Layout schema conformance, editable fields, rejected changes, linked frames, and a roundtrip through Layout’s native JSON adapter.
- PDF.js independently parsed the tender attachment and extracted the last line of a long description from the multi-page report.
- TypeScript strict checking passed for the page codec.
- Text frame heights are estimated before native layout. Extensive edits may need reflow after importing into Tender and exporting a fresh Layout document.
