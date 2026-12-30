# Layout PDF print scaling

The PDF catalog now requests actual-size printing through `/ViewerPreferences << /PrintScaling /None >>`. The output declares PDF 1.6, the version that introduced this preference. Readers that honor it show unscaled printing initially, and readers retain their normal print controls. Adobe describes the entry in section 8.1. [Adobe PDF Reference 1.6](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.6.pdf#page=572)

The shared export corpus checks the preference on selected pages with mixed sizes. An extracted native catalog and xref test first failed on the PDF 1.4 header in run `20261228T054937384Z-13541-993wkh`. The same test passed in `20261228T055002228Z-14351-8aoe51`. PDF.js checked the PDF version, print preference, titles, labels, and page bounds. PDFKit independently checked titles and labels. Poppler rendered the actual files at 72 DPI, and Sharp compared the dimensions and inside and outside paint samples. The native structure law additionally checks the header, catalog preference, cross-reference offsets, and stream lengths.

The pending proof build was pinned before this PDF change and does not include it.
