# Wasm Offload Deadline

Linked Wasm compiler finals now receive a 900-second minimum client execution deadline, bounded by the existing 1,200-second linked cap. The existing 3,600-second Wasm worker action, queue admission, native-unit deadlines, commands and cancellation remain unchanged. The caller applies the minimum only to a Wasm linked crate with link output or default output.

Changed `🌐️remote-execution/🚀️offload/🧬️schema/🔣️.json`, `📐️policy/🟦️.ts`, `🟦️.ts`, and `🧪️tests/⏱️timeouts/🔣️.json`; added `wasm-floor.json` and `wasm-floor.test.ts` beside the timeout fixtures. The language-neutral cases compare policy results with an independent SQLite expression, including a 209-second prediction, the 713-second observed class, unknown input, the cap, and ordinary/native units.

`repo tools exec --light bun -- test` for `wasm-floor.test.ts` and `native-final.test.ts` passed 3 tests and 35 assertions. `repo test-file` did not return after about 80 seconds and was cancelled. A concurrent sidecar change restored the previously missing `hasStoredWorkersAsyncV1` export, so the existing timeout suite loaded and its independent deadline oracle passed. Its delayed cache-health test failed with a timeout, and the still-running suite was cancelled after 60 seconds; this is not a full-suite pass. No heavy build was launched.
