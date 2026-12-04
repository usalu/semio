# Formula Cache Projection

OpenPyXL writes ordinary formulas with an empty `<v />` and reads these as uncalculated. The workbook projector previously parsed that empty node as a numeric cache, refusing the workbook; boolean and string types were also misrepresented. This projector is used by mounted editor and viewer windows.

The language-independent `formulaCacheCases` fixture covers absent and empty numeric, boolean and string caches, and populated numeric zero, boolean false and text. `audit-xlsx-empty-formula-cache.py` verifies each against OpenPyXL and compiles the actual Rust extraction functions with narrowly shaped XML dependencies. The Rust extraction failed on the empty numeric case before the change and all seven cases passed afterward. Whitespace-only cache text remains subject to existing parsing.

A native regression exercises a shared follower and an array formula through XLSX serialization, reopening and workbook projection. It has not been run with Cargo. `repo limits` reported zero over-limit entries; the model test aggregate is near the limit at 3946 of 4000 active lines and the base aggregate at 3700. This verifies projection and does not establish end-to-end mounted behavior.
