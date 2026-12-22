# Shared Cargo provenance lifetime

The component driver shares one Cargo build directory across passes. A finished pass can schedule provenance while another pass changes build-script output rosters. Discovery's physical owner correctly refuses a changed roster, causing a failed stage even as already-issued passes drain. Disabling the check would weaken the receipt.

A fair gate now lends shared producer access to Cargo passes, native jobs and reclamation, and exclusive observation access to provenance. It queues stage access before stage capacity is taken, blocks new producers behind a waiting observation and releases each grant on settlement. Cargo passes release their producer grant on completion; unrelated generation instances have independent gates. Existing compiler cache and receipt checks remain in place. Serial storage remains able to reclaim after its pass provenance finishes.

`repo tools exec --light bun -- test` for `🔒️provenance-gate/🟦️.test.ts` passed four tests and 23 assertions, including SQLite admission cases, queued cancellation and writer fairness, real directory stability and separate gate parallelism, and production placement/release wiring. This does not constitute a full multi-pass compiler or Sourcing acceptance run.
