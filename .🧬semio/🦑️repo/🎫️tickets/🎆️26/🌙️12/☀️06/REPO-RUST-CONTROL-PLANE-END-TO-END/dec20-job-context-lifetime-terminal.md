# Context-step lifetime failure

Run `20261220T071621977Z-3081-lpgkfn` sealed cut `55eb3f3b2270`, passed the graph and 587 workspace source checks, then compiled and published the repaired receiving crate. It ended with status 1 after 400.144 seconds. The artifact session restored 291 local and eight fleet units and published five newly compiled units.

The first failure is in `semio-framework-job-context-step`, observed-context line 75. Rust reported E0311, E0716 and E0597 from one closure. The `ReceiveScoped` constructor tied the receiver's operation-local closure and captured value to the incoming optional observer's longer lifetime. The scoped correction is being verified against the actual coherent retained dependency set. This run reached the companion after the earlier E0004 had been fixed.

The repaired context-step package passed a pinned metadata check from the same `q7166ce` dependency generation that reproduced all three frozen errors. Its observed-context source digest is `e6174aa1144454076ea5e846acbc7aeacc9a79adf05b33fa2b349ec9b1a11717`. The current managed replacement `20261220T072302749Z-11206-akellk` sealed cut `1b5fee0cd1e1` and captured this digest. A live process check tied the current install to the existing installed launcher. Only this replacement was running when checked.

The cut also contains guarded scheduler bootstrap output and local cache-miss reasons. The output parser now bounds diagnostics and individual line size across both process channels while preserving valid executable messages. The cache reasons reuse current receipt checks and carry no raw environment or file paths. [Scheduler output bounds](dec20-scheduler-bootstrap-output-bounds.md) · [Scheduler receipt misses](dec20-scheduler-receipt-miss.md)

At 07:28 UTC the replacement passed all 587 workspace source checks, published the 626-unit authored plan and entered managed Cargo. The authored plan reports deferred generated input for seven units, five Rust sources and 17 data files. Those deferred obligations still require compiler evidence.

The real managed retry compiled and published the repaired context-step unit at 07:30:04 UTC. Owned artifact session `q81a560` reports a local compile of 37.792 seconds and peak resident memory of 277,987,328 bytes, followed by publication. The release continued past both earlier receiving and context blockers. Signing and installed checks remain pending.
