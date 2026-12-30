# Structured source complexity

The catalog validator now scans the complete source incrementally before filtering. Every value contributes to the total-item bound; arrays and objects are traversed regardless of topic or payload selection. String values and object keys obey the declared string bound. Nesting obeys the declared depth without a fixed cursor depth cap. Selected output entries retain separate module accounting.

Added coverage for excessive nesting and total items in ignored payloads. Existing 91-entry fixture remains below its 1000-item bound, while the public host mode 5 limit of 100 rejects the whole tree. Traversal path capacity is provided incrementally by the owning source under its original allocation grant and retired with its catalog. A standalone Rust compilation attempt was cancelled while waiting for machine memory; no runtime validation completed.
