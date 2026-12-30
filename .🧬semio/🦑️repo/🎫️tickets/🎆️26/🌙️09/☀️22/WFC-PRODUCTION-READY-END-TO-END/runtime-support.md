# Bounded propagation support rows

The interactive solver previously retried a compatibility row without advancing when it exceeded 1,024 64-bit words. Its per-step budget was reset before each retry, so models with more than 65,536 patterns could stall indefinitely. The propagation cursor now retains its offset within the active compatibility row and advances it in bounded chunks. A JSON fixture and Rust test cover the 1,025-word boundary. The dense model representation makes a full-size end-to-end fixture expensive; the regression exercises the same row operation with a compact vector.

Validation: the independent lodash oracle in `wide-support-oracle.cjs` passed against the JSON fixture. The targeted native test `repo cargo --store=shared --configuration=prototype -- test -p semio-s-plugin-wfc-engine-job --lib wide_support_rows_advance_in_bounded_chunks` passed: 1 passed, 0 failed, 54 filtered out. Compilation took 33 minutes 35 seconds after the capacity wait.
