# Fleet named dispatch and release receipt audit

At 16:19 UTC the scheduler load view had four idle peers reporting at least 2048 MB free. The checkout replica owner with the installed native repo reader checked each peer through `namedSetup` for the Cargo capability and its platform. Two peers were ready. The others reported replica catch-up or a missing/stale setup record. Run `20261227T161919433Z-75986-60v71y`. Readiness can change before dispatch.

The live front trampoline imports `repositoryCommandPartitionPlanV1`. Its source selection for a specific `--on` target pins the runtime kernel and disables local fallback. The automatic target pins all nested kernels. Direct calls with both command forms returned these different plans in `20261227T162020117Z-87024-0h3i67`. The named route can remove the additional kernel promotion pressure. It remains subject to ordinary local admission, a coherent stored runtime, worker admission and source-cut checks. The readiness check does not establish that the currently installed runtime can read the newest fleet wire.

The Cargo check is already queued through the automatic target. A named retry requires first cancelling that pending request to avoid duplicate work. Supply the verified `darwin-arm64` platform explicitly to avoid a separate worker platform discovery. A fresh named setup check is appropriate when selecting the worker.

The all-peer `peers` route could not read the fleet divergence report within its five-second bound. The named path calls `namedSetup`, then the worker checks the source cut. The result is a supported narrower placement path and leaves worker authorization and work admission in force.

A generic remote `run` operation does not carry the generated site to the requester. The worker's returned build artifact path calls `cargoWasmArtifactsV1`, which selects named Cargo package `.wasm` outputs. The graph generation adoption has its own sealed head and does not return the static site tree. The local Pages build still requires a managed site artifact and its receipt.

The release matrix requires twelve ordered passing lanes, the same receipt at both ends of the run and a verified matrix before dry-run and actual promotion. The publisher separately checks the candidate's pinned manifest and content. These source-level findings do not establish that a release candidate or browser run passed.
