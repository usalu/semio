# XLSX inference source boundary

The descriptor cut `10bc82cbd169` reported 266,002 bytes in the XLSX base-inferences owner against 262,144. The existing direct worksheet-primitives crate already owns worksheet observations and has the model, XML and value dependencies needed by the independent worksheet-cell traversal and resumable attribute cursor.

The worksheet cell module is now mounted by worksheet-primitives and reexported at its original inference path. The attribute cursor moved alongside it and is also reexported at its original path; two existing bounded advance methods are public across the crate boundary, and a read-only index accessor replaces three field reads. No limits, Cargo dependencies or public inference paths were removed. The attribute-cursor body matches the cut except those visibility/accessor changes and whitespace; the traversal body changed its imports only.

The actual source reader and Rust compilation must verify both crate boundaries and the cross-crate types. No Cargo build was launched by this task.


The actual `readRustSourceClosureV1` under wasm32/wasi cfg (without generated-owner accounting) reads 227,774 source bytes in 18 files for live inferences; the worksheet-primitives read totals 45,678 input bytes in 9 files (runs `20261227T102542264Z-93322-2vq91w`, `20261227T102556994Z-94054-iuqaji`). Both are below 262,144 bytes. The same reader reports 272,048 source bytes in 25 files on the old cut, differing from the driver observation because the input configuration/accounting is not identical and the shared live tree also changed. The actual component compilation remains the final cross-crate verification.
