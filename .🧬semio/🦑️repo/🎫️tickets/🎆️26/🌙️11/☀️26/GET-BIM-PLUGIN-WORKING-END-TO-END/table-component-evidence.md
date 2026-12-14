# Dining Table component frontier

After the second lamp override relation #2277, the next source component is ordinal 10, cmp-table-dining, family fam-table (Furniture). Its free-standing placement is (5, 5.6, 0), with zero yaw and no mirror. Two authored overrides select depth 0.9 m and width 1.8 m. The family has five visible cuboids in source key order.

Both retained IFC captures agree on the family authoring rows #2278–2281, IFCFURNITURETYPE #2282, mesh #2283–2284, body and placement #2285–2289, IFCFURNITURE #2290 and the override rows #2291–2294. The source-driven verify-dining-table.mjs independently evaluates authored expressions and overrides and reproduces all 40 ordered points and 60 faces in both captures. SHA-256: 749b856f6aab798eea9c7a0cb10a532c4fedc3e1d7355abd831816389335ea8b.

Private staged deltas against inventory c34f81ef7c10529d85d4d29ceb28c413f45b592bb8a529ea0e9c0849143dc4ce: table-family-transition-delta updates SHA-256 f6c1f6391ceab91b1f5b4b8703da8d5bcb44b4d6bb2f42f4b369b5d33eea2764 and subsequent table-overrides-delta updates SHA-256 f1ee27005a31b91e21996d150d049f5d9db9d84e19c5cbdef082a8d365372c2b. table-component-fixture-splice.rs covers the expected chain; its SHA-256 is 1ac7a709fecae0c26232df84dc5ebbc929c6a35c0538ff4ebbf6966b147573e2. Rustfmt parsed the candidate sources; no Rust build or fixture execution was performed.
