# Draw release browser acceptance

The repository-owned Draw browser acceptance script has a release mode. It requires the exact staged release version and opens the self-contained Pages editor in the blank-start journey configuration. The runner requests the manifest directly before browser launch and rejects a preview or a different release version. Each fresh browser context must receive the same release version and entry in the manifest requested by the boot code. Reports record the release identity and Chromium version when the browser starts.

The release pin unit test passed. A separate loopback test invoked the real journey CLI against a controlled manifest and proved three refusals without launching Chromium: an inherited non-journey name, a preview, and a production manifest with a different version. The runner passed Node syntax checking and the managed script passed an isolated Bun transpilation check. This does not verify the positive browser run or a fresh Draw distribution.

The focused coalesced pen and crop browser journeys are available in the release runner. Their separate pixel and geometry oracles passed. Both journeys still need a mounted run against the current candidate.

A native fleet request was accepted by g1-m17 and completed snapshot capture. It exited before compilation when the worker could not route the nested wire-format test module. The follow-up targets the actual Cargo companion crate entry that includes the wire-format and retained-gesture suites. This worker route has not produced a test result or a browser artifact. The official Draw WASM and frontend jobs remain live in host admission.
