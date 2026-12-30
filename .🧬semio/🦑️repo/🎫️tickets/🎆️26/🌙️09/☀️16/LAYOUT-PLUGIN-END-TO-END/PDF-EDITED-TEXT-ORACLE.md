# Edited PDF text oracle

PDF.js extracts the archived edited PDF as individual glyph items, with a line break after `LAYOUT-`. The previous oracle inserted spaces between each item and rejected the correct marker. The oracle now preserves extracted spaces and line endings, matching across line wraps without adding spaces. Independent run 20261226T231238012Z-22372-jrvwmd verified the exact marker, absence of stock text, two pages, 400 × 500 portrait dimensions, and rejection of an absent marker.
