# Byte file URL neutral vectors

The ticket fixture records 16 literal byte-file URLs covering the valid bounds and refusal of malformed size, zero, leading zero, out-of-range size, root/scheme case changes, wrong scheme, image references, multiple references and suffixes. The actual TypeScript parser and formatter agree with the fixture and an independent SQLite canonicality oracle: 35 assertions passed in run 20261228T151202469Z-51521-4ag9m0. The Rust implementation was not edited or compiled by this task.
