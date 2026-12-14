# Signed Layout Owned Composition Draft

## Current seams

The prepared playground owner retains its source cut, sealed `PreparedComponentCutV1`, private overlay, and demand while its child runs. Its launch/serve closure is private. The browser completion reader already exposes `withPreparedBrowserCompletionsV1`: it validates the cut, exact independent component plans, completion, model and browser byte receipts, holds the artifact group and rechecks around its callback. The weak-map branded group is valid only inside that callback. This is stronger than the initial audit's description of completion publication alone.

`publishPreparedPlaygroundActivationV1` uses this retained group only for Sourcing and releases it before returning; non-Sourcing Layout uses an ungrouped publication. The build driver emits Layout completion only if its actual build plan is one independent singleton: one pass, one package, no jobs or stage dependencies. The observed selection has not been established by a real capture. The retained completion cannot prove an activation or renderer merely by sharing a cut digest. The current activation receipt publication has no retained activation capability exposed to this path. The independently built WGPU output is not authorized by the React request, and the launcher selects resources outside this group.

## Bounded design, not an apply-ready patch

1. Extract the private prepared owner orchestration into an internal callback-based owner; preserve its issued invocation, cut, overlay, demand, cancellation, and retry boundary. The callback must run before any owner closes and must not accept caller-supplied paths as authority.
2. Under that cut, derive the Layout row from the captured catalog and call the existing completion-group owner. Refuse unless its real singleton plan and exact Layout target are eligible. Retain the group through the entire signed run, including final rechecks. Deriving completion paths from an unowned digest is not a substitute.
3. Add a real activation owner that retains and rechecks the exact published activation plus support and font inputs; bind it to the retained completion and prepared cut. Qualify and retain the actual renderer publication separately. Decide lock order and avoid reacquiring an artifact already held exclusively before connecting these owners.
4. Execute the actual isolated Hub fixture inside this composed lifetime via an issued, cancellable owned child, rather than passing an invented in-memory token across a process. Bind the child to the held source root and actual verified publications via a scoped protocol; ensure failure, cancellation and child exit unwind every owner. Preserve the fixture's live Hub session, disposable document and observed actor checks.
5. Recheck all retained owners and the prepared cut after the browser and before reporting success. Test early release, wrong invocation/cut/renderer/activation, byte mutation, cancellation, child failure and success; validate real plan eligibility and actual cross-process custody.

The missing activation and renderer custody and the child protocol are architectural requirements, so a textual callback graft would falsely imply end-to-end authorization. No production changes were made.

## Checks

The isolated fixture in `🗑️generated/layout-owned.test.mjs` reads and executes the current source functions for completion roster and eligibility against language-neutral JSON cases; Ajv supplies an independent roster oracle. It passed two tests via `repo tools exec --light node -- --test`, run 20261211T022042050Z-71269-v0q3vs. This proves predicate behavior only, not a held artifact, activation, real component plan, or signed browser run.

`repo test-file` for both existing completion tests and the draft fixture failed before running tests because the unrelated CAD Vitest config's Tailwind import was refused by captured-source admission (runs 20261211T021832532Z-68428-q38rrv and 20261211T021937141Z-69794-p2r3ac). No native build or browser was started.
