# Empty Numeric Worksheet Values

A non-formula numeric SpreadsheetML cell with an empty `<v/>` was refused during workbook projection because the empty text was parsed as a floating-point number. OpenPyXL reads it as a blank cell. Editor and viewer workbook projections use this extractor, and snapshot validation uses the same path.

The language-independent numeric fixture covers absent and empty values under the default and explicit numeric types, zero, and a negative decimal. `audit-xlsx-empty-numeric.py` compares all five cases with OpenPyXL and compiles the actual Rust extraction functions with narrowly shaped XML dependencies. The empty numeric case failed before the change and all five cases pass afterward. Whitespace-only numeric text remains invalid and zero remains numeric.

The native regression covers serialization, decoding and projection of the explicit numeric empty cell, but has not been run with Cargo. `repo limits` reported zero over-limit entries; the model test aggregate was near the limit at 3947 of 4000 active lines, and the base aggregate at 3700. These checks do not establish end-to-end mounted behavior.
