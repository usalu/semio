# Native tender amounts

The Rust model rounds each quantity times unit price to cents and adds the rounded line amounts before applying VAT. Monetary midpoint ties round away from zero. The same safe-integer limits as the browser reject overflowing line, section and grand totals. Section totals include descendants until the next peer section.

The Rust JSON reader uses the existing JSON library’s correctly rounded float parsing option. Decimal conversion also matches JavaScript’s choice of an even final digit when two shortest decimal representations are equally close. The fixture with a price of 84207931752689.125 as a binary float verifies that JavaScript’s decimal spelling yields 8420793175268912 cents.

The native viewer uses the Rust amounts for line and section subtotals, VAT and the grand total. Decimal separators follow the viewer locale. The editor offers the authored Lakeside Pavilion example through the native example catalogue.

Stable offline Rust tests passed all six checks. The browser shared fixture and Rust agree on 2401 net cents, 194 VAT cents and 2595 gross cents. An independent comparison with Node covered 99,961 finite binary floats and found no shortest-decimal mismatches after the tie correction. Native component mounting and UI execution were not part of the standalone Rust check.
