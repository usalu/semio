# Page Drawing parent routing and Layout integration

The previous goal turn made progress. This turn rechecked the actual repository and advanced the original goal without narrowing its acceptance criteria.

## Drawing input and publication

- The Layout pointer-up schema now retains the host's actual release point, viewport, modifiers and cancellation. The existing React and WGPU hosts already send those values. Invalid viewports and cancellations provide no placement sample.
- Layout's Drawing affine now projects a pointer through the inverse of the exact fitted canvas placement used to paint it, including independent scaling and rotation.
- The Drawing child gesture owner takes explicit coordinates in the selected child's world space. It checks freshly issued child command authority and the original parent operation, holds a bounded gesture in the existing mounted registry and fences its window, utility, and member revisions. The standalone Drawing route still uses its own viewport.
- The retained framework job now lends its existing instance owner to work that needs gesture continuity. The boxed work forwards that borrowed hook. This keeps the producer's existing retirement ownership.
- The live `patchPage` command now permits the child publication lane that its qualified artboard writer actually emits. Framework publication checks the child lane before applying the prepared edit.
- The current Layout parent pointer job still needs to retain each original pointer command, prepare and qualify the synthesized child command, and publish its Drawing edit in the parent-sized ownership scope. The shape tools remain unexposed while this path is incomplete. Mounted same-child undo, redo, export, and reopen are unverified. [Input audit](page-drawing-canvas-input-audit.md) and [publication audit](page-drawing-child-publication-audit.md).

## Verification

- gl-matrix and SQLite independently matched the three projection and three release cases in `20261210T185445502Z-96360-ejlc8w`.
- Pinned native Rust executed the current source projection and release methods with the six neutral rows and the singular guard in `20261210T190352519Z-13594-2rc739`. The [isolated harness](layout-drawing-projection-native.cjs) uses small boundary types. It is not a compile or execution of the full plugin or its mounted jobs.
- Pinned rustfmt parsed the Drawing owner, borrowed framework hook, Layout publication and authored Rust regression in `20261210T190255443Z-12485-ivw4wp`.
- The owned Hub/Layout Rust selection `20261210T173750112Z-63905-9mnp7s` was cancelled after the live lease report showed its token generator still waiting on a tool image held by existing services. It exited 130 in generated-source preparation, producing no test verdict. The services were left running.

## Parallel work

- The signed React picker now drives the signed actor's own worker media crossing. Signed worker upload effects use the existing scoped Store uploader with a private receipt sink. The real React adapter and the actual worker handlers passed focused simulations including the exact guest completion request and delayed Hub receipts. The real signed browser journey remains unverified. Signed Package reads and the hosted paid replay are separate remaining work. [Signed ingress evidence](signed-original-media-ingress-2026-12-10.md)
- Shared DB lifecycle now retries transient backend-close failures using its retained executor and a delayed wake, with terminal refusal preserved for nonretryable failures. The request to compile the exact tests timed out. The LOG public gateway remains disabled pending direct-record deduplication and validation. [Payload ingress evidence](payload-ingress-milestone.md)

- The current Patch Page contract and neutral artifact/child expectation matched in `20261210T190743106Z-18447-rvlaj0`. The real mounted publication remains unexecuted.
- The current retained child projection and paid command admission sources parsed in `20261210T190729645Z-18194-flmko7`. They are not yet connected to the Page Drawing job.
- Registry, driver and filesystem close-retry sources parsed in `20261210T190705740Z-17804-d5slh4`.
- The cancelled native selection's reservation was released. The earlier snapshotted TypeScript run still awaited a host grant due to swap pressure and supplied no verdict.
