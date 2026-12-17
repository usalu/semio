# Draw segmented output cold-page demand, 13 December

The captured coordinator export Work `09c0d3a673b810142d4ed13dad75499aa45517bd450b12084879a60fb2dd775c` still asks only for the fixed vector-header push demand when a page is pending. The coordinator queue capture `wgpu-mounted-draw-editor-and-raster-dec13-export-queue-dependencies-peer.zip` (SHA-256 `1a73efcc248df5daf9fdfdfc618bd0095e353d938812ef9ccfd19b019ddcec51`) identifies producer `650aed2f40d880231d6640a80a0c2194e3ee7d09efccbd2afc793954612efff5` and slot pages `de7c49a6555d3f4fc7c59e81ef7f460fb7852b32a4e8b00273d489bdd965a5b1`. Both equal the locally tested inputs.

At the first and 65th pushes of the 65-chunk native fixture, the original fixed quote has zero page capacity and the real push returns without changing its retained progress or source pointer. A producer following this exact quote can repeat that no-progress turn. This establishes the quote mismatch; it does not establish the cause of the previously observed browser timeout, whose actual later grants were not captured.

The staged `draw-output-cold-page-composed-dec13.patch` (SHA-256 `fcd11f3332d4c010f55f8a58ac9dfbb7538a3d3cb5d08630ad12d31c0f6f1b29`) adds a queue-derived quote that includes a cold page and switches Work to that quote. If the queue is locked, it conservatively includes the largest possible page. The successful push still requires a separate following turn after reservation. Output hashes are slot page `4992a217732a89f555bf6caacf939b5d22b91bbf961806b88d9baa826991ec71`, producer `843d258a8046501881ce00eb76f3bd2a214c6bac44bf20669c14e0279ee27dcd`, and peer Work `c1a33d702eb79066a46e628f038ca958bb43ab9c471d613c3b8ee80d71e17f86`. No live sources were changed.

The separate `draw-output-cold-page-native-tests-dec13.patch` (SHA-256 `b28452e8811337859ce718139caf00a5854bdf3e79e915a325358b628cb5b38e`) is guarded against local test source `d37c9852876617b7d16ad2503a409a0ca39d070fbf1fa3ca200d367cd437ccba`, which was not present in the coordinator capture. It extends the existing real queue law to first demonstrate old-quote refusal, then fund page reservations and vector donation exactly from the new quotes, and exercises busy-lock quote and paid owner retirement.

`run-queue-cold-native-dec13.py` compiles the full staged current media crate with cached real job/effect dependencies and runs nine original producer tests. All nine passed, including 65 chunks, cold reservations, source pointer preservation, contention, and controlled owner retirement. The private stage adds one missing import to an unrelated existing picker test to make the crate test build compile; it is not part of the production patch. Re-run with:

```text
repo capacity run --memory=1536 -- repo tools exec --light python3 -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/run-queue-cold-native-dec13.py
```

A patched full media rlib and its compiler response are retained in `🗑️generated/queue-cold-native` for the separate real Work fixture. The queue tests alone do not prove full Work output reconstruction, independent base64 comparison, or cancellation mid-export; those remain the coordinated Work test's responsibility.
