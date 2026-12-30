# Store engine source boundary

Forms component run 20261227T072425802Z-64850-jpdnpl reported 266061 bytes against 262144. Consolidated the 22 identical ordered terminal-shell ManuallyDrop calls in close-host-drop-and-pair-merge into a local macro, preserving every field and the surrounding witness and panic guard. Source reduced 13420 to 12800 bytes, a 620-byte reduction; this alone does not meet the previously reported aggregate bound.

Independent Python extracted and hashed the ordered fields before and after (20261227T074321703Z-11811-pgr2tv and 20261227T074350162Z-12858-1l5vja): 22 entries, SHA-256 e3f1660cf8cc4f3d32d7b667324db61c38a462975dda1424fdb1ff10ba9d9b09. Tree-sitter parsed the changed Rust file (20261227T074359782Z-13494-zn3c2n). No Cargo or native execution was started; compilation and runtime tests remain pending.
