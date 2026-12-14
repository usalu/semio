# Leased IFC4 Scalar Arguments

Private real successor `house-ifc4-leased-real-argument-delta` manifest `4da62a597f1a563c2671d2d1484e8119ccc4129a9ca61000274045b4c4a66669` adds real values and a signed-zero fixture. Text child `house-ifc4-leased-text-argument-delta` manifest `1a3645fbd257a0ab52965fe2e813bab8c17e57ba10f68a704381749fe157e4c6` incrementally copies source-leased UTF-8 strings, enums and canonical binary values through retained buffer accounting. Binary padding and digits are checked one character at a time.

Integration successor `house-ifc4-leased-all-scalar-args-delta` manifest `35575a955f8f971dcfac7e29d7a54f15a6bdb35c6aef6734e0d9ae8da1bc829b` moves the resulting value to the paged argument owner, closes the text child and only then appends. Its original lease fixture covers Unicode, enum, binary, signed zero, denial and retirement. Successor `house-ifc4-leased-text-arg-fixture-delta` manifest `c40e83af612994fae8b9d3b19dceb41e232da4561dfc356a0344e3480bb79c74` adds zero-length string and invalid binary rejection.

The text receiver currently fails closed above 2048 UTF-8 bytes because the semantic payload is still contiguous String custody. Nested aggregates and typed values remain unsupported. Rustfmt parsed the staged source; all Rust fixtures remain uncompiled and unrun. No Cargo build or live source changes.
