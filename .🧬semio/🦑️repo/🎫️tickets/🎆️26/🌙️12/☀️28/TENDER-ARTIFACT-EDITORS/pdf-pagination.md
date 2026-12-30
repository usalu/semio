# Tender PDF pagination

The PDF body measures wrapped lines before placing a position. A position of up to 33 lines stays on one page. Consecutive section headings travel with the following position when they fit together. An oversized position starts with its heading and continues on subsequent pages under a localized label with its position code. A position without a code uses its document ordinal in the label. Net, VAT allocations and gross stay together whenever the summary fits on one page. A longer summary receives localized continuation labels.

The JSON fixture covers nested headings at a page break, positions that fit exactly one page, the totals boundary, German continuation labels and English unpriced invitation pagination. PDF.js independently extracts the rendered page text and checks content placement and the order of every description paragraph. The first fixture failed on the original renderer because it placed the position title on page one and its description on page two.

The seven directly related test files passed all 23 tests. Strict TypeScript checking passed for the new test and its imports. The native Tender test suite passed all 707 tests across the plugin and its formats.
