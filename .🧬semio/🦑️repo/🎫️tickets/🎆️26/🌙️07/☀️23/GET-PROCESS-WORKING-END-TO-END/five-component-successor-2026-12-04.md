# Five-Component Successor Publication

The opt-in `--all-components` path captures a fresh tagged source lane and keeps its holder alive through locked graph preflight, five builds, independent dependency proofs, publication, activation, identity verification and grouped Firefox. The inventory is `process-acceptance-components.json`. Every preflight completes before any build; a previously tagged graph is reused only after the existing source, workspace, toolchain and graph checks pass. Process reserves 4096 MB, while Robotic and each material reserve 2560 MB in the history controller configuration.

The successor uses `native-<source-tag>/target` for raw artifacts and markers and retains the shared `native/build` intermediate store. The publisher, proof runner and grouped identity checks use the same tagged target. A caller of a V10 companion that independently verifies publication must pass `PROCESS_ACCEPTANCE_ISOLATED_TARGET=1` along with the same `PROCESS_ACCEPTANCE_SOURCE_TAG`.

The optional `--prior-controller` takes the path to a controller terminal receipt. After builds and proofs and before any shared publication, it waits for a complete terminal phase and numeric status; failure is a terminal result and does not erase the old evidence. Use the actual V9 cold controller terminal path for this guard. Existing preview-stop gating remains in place. V9 cold checks shared deployed and modwork receipts, so its terminal is necessary before overwriting them. This change does not itself launch or cancel any work.

The portable five-component fixture checks all proof commands, source workspace selection, isolated artifact paths, the five identity checks and refusal on proof or identity failure. Independent Ajv validation checked its inventory and identity format. The existing cancellation and locked graph receipt tests passed, as did shell syntax and a zsh check of all five memory selections. Actual five-component locked graphs, compilation, proofs, publication and Firefox remain to be run on the new source; the tests are not evidence of those outcomes.

## Live dispatch

The full-d1204-wasi-material-v10 controller is live with an exclusive claim. It requested a fresh source lane through normal capacity admission. Its publication guard waits for the V9 cold controller terminal, and the previous browser owners are already terminal. The successor has an isolated final artifact target and keeps the shared intermediate Cargo build directory. Mounted Viewer, Chromium and cold-law companions have live claims for the same successor source tag. Mounted Viewer and Chromium explicitly select the isolated output because their activation verifier checks the raw files. The mounted Viewer also requires the existing native archive runner. No V10 graph, artifact, browser, or cold-law verdict has been issued.

## Independent live checks

The successor controller and its three companions continued to own live process claims. The prior-controller guard targets the still-live admitted V9 cold controller terminal. The successor checks holder liveness while the stage is running and derives the same isolated final target for build, dependency proof, publish, and preview verification. The liveness polling is separate from the independent dependency and publication evidence. The selected Process workspace lock differs from V9 following a raster dependency update elsewhere in that workspace. The selected Robotic lock and its workspace manifests match V9. The fresh source plans remain the authority for whether either graph is current.

## Source capture admitted

The active V10 source holder received its 1,024 MB booking and entered source capture attempt 1. This is the first source round for the successor. Wait for the consistent sealed receipt before interpreting any locked-graph check. The strict eight-file TypeScript controller remains live in its captured Actor generation path. The earlier Actor exporter and funded fourteen-law selection have passing verdicts, while the strict closure still awaits its own result.

The live holder sealed sha256:f478e54778d0d0d7b8f8b7c2b33105cad09d346281e39b725c1f6a1d47a294b9 with 178,423 files in the distinct V10 lane. The five locked graph checks are the next source-bound gate.

A byte-level comparison confirmed the nearest Cargo lockfile for each of the five held component workspaces matches its live authored counterpart. In particular Wood and Concrete carry the repaired 955b91224745 and 28b5150f3dfc locks. The controller started the Process preflight and its 1,024 MB request is pending. A byte match does not establish that Cargo accepts the lock graph.

Cargo accepted and the receipt verifier recorded the V10 Process locked WASI graph. The real preflight used the sealed V10 source. The controller advances through the remaining four locked checks before compiling.

All five real locked preflights passed on the same held V10 source. The Process graph has 1,043 units. Robotic, Wood, Concrete and Metal each have 829. A separate check compared the saved graph bytes to each receipt hash and verified the source digest, component lane and actual --locked argument. Component compilation and publication remain pending.

### Linked Process WASI component

The managed Cargo command completed the Process component optimized `wasm-prototype` profile in 94m 44s. The controller build receipt recorded exit 0. The output was 296,582,675 bytes, started with the component-model binary header and independently hashed to `af85822dd561c4179f1d5bb4afe3c91ed234caad37f7395eaaa188e0b0fb94e4`. Its sealed run receipt remains consistent at `sha256:f478e54778d0d0d7b8f8b7c2b33105cad09d346281e39b725c1f6a1d47a294b9`. The Robotic launch is next, waiting for its own 2560 MB host reservation. Component validation, publication, activation and browser verdicts remain pending.

An independent streaming check parsed the complete top-level WebAssembly component framing through EOF and verified the three embedded core module headers. Browser transpilation, descriptor probing and provenance verification are still handled by the publication controller.

An independent streaming check of the actual Process Cargo dep-info normalized 7,905 paths and found no live source input. It hashed 7,909 sealed paths, including the additional manifests, lockfile and toolchain input, against the snapshot manifest. It also checked the source-bound build-start receipt and input timestamps. The separate snapshot Cargo configuration is handled as an intentional override by publication.

The V9 cold test invocation reached compilation of `component_cold_process_patch`, then rustc rejected its fixture at line 244 with E0277 because `ViewModel` has no `Default` implementation. Cargo returned 101. This provides no cold law verdict. The V10 successor cold controller uses a fresh managed native source snapshot for its actual candidate execution, while its source tag separately verifies the immutable deployed component custody. A test-fixture fix can enter that native snapshot without rebuilding the sealed V10 browser component.

The live cold test fixture now initializes `ViewModel` through the public constructor and preserves its declared editor mode and workpiece window fields. The pending V10 cold controller will capture the updated fixture under its fresh native source snapshot once V10 is published. This source inspection does not establish a passing native test verdict.

Actual Robotic Cargo PID 87643 was verified running from the sealed V10 source tree, with `--locked` and target `wasm32-wasip2`. Its graph receipt carried the same source digest as the process component. The component has not yet linked.

The linked Process artifact is 296,582,675 bytes against the sealed browser prototype policy limit of 536,870,912 bytes. The browser publisher can use the linked binary directly without the oversize stripping path.

### Linked Robotic WASI component

Robotic completed its locked, optimized WASI build in 36m 04s with exit 0. The output was 53,880,926 bytes and carried the WebAssembly component header. Its independently read SHA-256 digest is `1d2a2734052feced87074eb3ba857d60cfde74f3992c96746fbb0987c978abca`. The controller then dispatched Wood, which is awaiting the 2560 MB host reservation.

Robotic cargo dep-info named 4,305 normalized paths with no live workspace source. An independent streaming check compared 4,309 source digests with the sealed manifest and checked the build-start receipt and input timestamps.

### Linked Wood WASI component

Wood completed its locked, optimized WASI build in 24.18s with exit 0. The output was 53,885,814 bytes with a WebAssembly component header and SHA-256 `9630499a3087cebe73541f7d4fb24a3b72afc579e7be5cd91ff00b9589b7bf15`. The log announced 2 distinct package compile starts. The controller dispatched Concrete next.

Wood Cargo dep-info named 4,305 normalized paths with no live workspace source. The build-start marker repeated the sealed V10 source digest, and independent hashing matched all 4,309 sealed inputs against that manifest.

### Linked Concrete WASI component

Concrete completed its locked, optimized WASI build in 37.83s with exit 0. Its 53,880,878-byte component hashed to `0510c47feaa963cc9410555ce7afd447a56f2bce6ebe9a5392c81b399697f720`. The compiler reported 2 distinct package starts. An independent check confirmed 4,309 sealed source digests and no live workspace source paths in Cargo dep-info. Metal was dispatched next.

### Linked Metal WASI component

Metal completed its locked, optimized WASI build in 30.57s with exit 0. Its 53,883,184-byte component hashed to `8f3d0ea6d1b9df9c5f5585d19c55dac8095cc0966e349ceea91e9bbfb5d015cc`. The compiler reported 2 distinct package starts. An independent check confirmed 4,309 sealed source digests and no live workspace source paths in Cargo dep-info. All five V10 artifacts are now linked under one sealed source, and the publication controller is still active.

### First three browser bundle receipts

Process, Robotic and Wood published browser bundles. Their deployed receipts match the independently hashed linked WASI files, and their deployed descriptor bytes match the recorded descriptor digests. The same controller is publishing Concrete next. Full activation and test execution are separate pending stages.

### All five bundles published and activated

The controller recorded `published status=0` after activation and provenance verification. The deployed receipt, descriptor bytes, and identity output for each of the five bundled components match their independently measured link witnesses. The grouped Firefox controller started and the V10 cold controller was released to verify the candidate and run its separate managed native capture. Browser and native verdicts remain pending.

### Live Firefox acceptance preview

The grouped Firefox acceptance preview bound to 127.0.0.1:6022. A separate local request returned HTTP 200. This is the preview owned by the acceptance controller. The standalone development launcher remains on its own capacity request.

### Firefox document scenario interruption

Firefox Panels finished all 13 actions with terminal status 0 and zero console or runner errors. The next Docs report finished 27 actions, including a successful final Demo restoration, but terminal status 1 recorded two strict WebSocket errors. The Warden suspended preview grant PID 41445 at 1796392021168, and the Docs report recorded the two errors at 1796392058249 and 1796392058504. The preview process tree was stopped at inspection and a direct HTTP request timed out. Preserve the failing receipt and rerun the exact scenario under an uninterrupted admitted preview. The current grouped controller remains live and owns its preview.

### Viewer runtime ownership failure

V10 Firefox Viewer finished its document round-trip, including the final exact Editor document state, and failed on a strict console error during V11a. The Viewer workpiece dispatched setHover, but process-workpiece-view did not declare the action. This diagnostic is a product action-contract failure, independently of the preview suspension and Steps fixture defects. The original deployed receipts and strict failure report remain preserved. A source correction to a shipped Viewer component requires a new build and verified publication before its browser acceptance can pass.
