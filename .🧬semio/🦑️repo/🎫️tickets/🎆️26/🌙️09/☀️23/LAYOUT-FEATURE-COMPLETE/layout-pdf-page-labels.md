# PDF page labels

The export writes the authored page names into the catalog’s PageLabels number tree with UTF-16BE text strings. The tree uses the zero-based order of the exported pages. Unnamed pages use the decimal number from the source document, including a nonadjacent or single-page selection. The label writer consumes up to 256 encoded bytes per turn and retains its offset at a Unicode scalar boundary. It adds no PDF objects and leaves MediaBox, TrimBox, BleedBox, and painted content unchanged. [PDF 32000-1, §12.4.2](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=382)

The independent PDF.js reader returned no labels against the prior catalog in `20261228T030047587Z-3154-7wduip`. The current Rust catalog and page-tree states passed two neutral cases in PDF.js and macOS PDFKit in `20261228T030124264Z-4751-l72wqv`. The cases cover a nonadjacent selection, a single unnamed page, parentheses, German, Japanese, supplementary characters and a long name that crosses several turns. Poppler and Sharp verified geometry, the painted rectangle and paper pixels in `20261228T030327056Z-10208-xnf0fq`. The mounted native export regression uses Lopdf and the same fixture. The mounted regression and a fresh Pages build remain pending.

## PDF document title

The PDF export includes the authored Layout name in the document information dictionary for whole and partial jobs. When the Layout name is empty, the writer omits the dictionary. The writer emits Unicode metadata in the same bounded UTF-16BE chunks as page labels and indexes the metadata object through the existing cross-reference table.

The title regression was red in `20261228T034706223Z-58202-vrmtrk`. PDF.js and macOS PDFKit recovered the authored name and labels in both selection cases in `20261228T034736936Z-59505-5aa5ju`. Poppler and Sharp verified geometry and paint in the same run. The native integration fixture now also checks the indirect information object through Lopdf.

