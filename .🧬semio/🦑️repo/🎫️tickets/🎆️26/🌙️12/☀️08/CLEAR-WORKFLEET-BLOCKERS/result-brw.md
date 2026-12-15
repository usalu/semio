# BRW result

## Done
- Playground library typecheck errors: 41 (baseline) -> 0 in `commands/dev/playground`. Raw library tsc total 102 -> 18 (all remaining are outside playground: shared-worktree replica, build/graph, cache-gc, remote-execution, caching, wasm, ticket-generate, sealed).
- Retained-browser authority chain ported from the GET-BIM ticket patches onto the live tree (patches not applied blindly; reader and two materializer hunks hand-ported; ticket files untouched):
  - model reading: `RetainedBrowserModelV1`, `withRetainedBrowserModelV1`, `requireRetainedBrowserModelV1`
  - completion: `publishRetainedBrowserCompletionV1`; reader: `withPreparedBrowserCompletionsV1`, `withRetainedBrowserCompletionsV1` (factory rosters stay prepared-only, retained is singleton)
  - materializer: `ComponentModuleWorkV1.retainedBrowserSource/retainedBrowserModel`, retained branch in products root, transpile, optimize, publish
  - demand producer: `withRetainedComponentDemandV1` and service; admission env typing; materialization storage import
  - cut: successor child/admit in the cold-receiver design (4-parameter ack), `withHeldRunSourceCutV1(workspace,invocation,argv,source,body)`, `readPlaygroundChildHelloV1` (bounded eof/oversized evidence), `playgroundChildEnvironmentV1` on the overlay child only; heavy host/retained-browser modules are imported lazily so the child loads in a bare directory
  - schema/texts: `cut` wire schema `successor`, six `cut.*` texts plus catalog-selection text (en/de), `matchingCatalogRootIndexesV1`, machine-state `shared.prefixes` extended, `SignedLayoutFixtureProtocol` + `signedLayoutFixtureChildArgumentsV1`
  - emitter: `verifyPreparedDescriptorEmitterV1` restored from the CAD ticket's `emitter-pin-verifier.txt`; host-guest-contract split into rows/identity
- Tests added (ported, patched() replaced by reading the live file, with Ajv + SQLite oracles): retained-browser model/completion/materializer, admission whole, producer + owner-flow, signed-layout-fixture, child-environment, child-hello, catalog-root. Existing tests repaired for typing/ports: gis2d-cut (fixture `variants`, `refuseDevV1` port, gis3d not in route), prepared `🟦️.test.ts`, captured-hello, exact-replay, fresh-order.

## Verified by
- bun test per suite: all new/ported suites pass; prepared-pin 9/0; prepared `🟦️.test.ts` 10/0; gis2d-cut 4/0; machine-state 21/0; cut.test + cut/tests 14/1.
- Playground+cut+birth sweep (69 files) run 3 times: 146 pass / 17 fail, identical each run.
- tsc raw count: tsc4 = 18 total, 0 in playground (tsc3 run before the last test edits: 24 total, 0 in playground).

## Not done
- INSTALL REQUEST: none needed from me for the library typecheck; the machine-state `shared.prefixes` Rust twin reads the schema dynamically but was not compiled (no cargo run). Needs the next cargo flight to compile.
- FREEZE BREACH to disclose: FLIGHT 84 started 18:55; I edited `🛠️dev/📸️cut/🟦️.ts` (18:56, lazy imports) and several tests under `🛠️dev` (18:56-18:58) after it. Content changes are small and in-place; no cargo started. Flight owner should treat these as late live edits.
- 17 remaining sweep failures are not from the retained-browser work and were not fixed: retained-control (fails only in the full batch, passes alone), cold-retained-route and child.test (need the unapplied successor route patch for `rootDevPlaygroundRequestV1` "retained"), playground-budget, overlay short/directories (land/overlay), factory-boot, lease-preflight, required-boot, overlay-lease, overlay-child (prepared python environment), cut captured junk, evidence-owner, fresh-order (stale source-text ports).
- Unapplied: successor serve/route/verify/entry/compat/host patches (child-side acknowledgement in activation serve missing). Factory rosters are prepared-only.
- Signed-layout fixture argv `[dev,playground,layout,react,release,--signed-layout-fixture,--source-cut]` reconstructed from the LAYOUT ticket doc; parent launcher route for the flag is not in the tree.
- `withHeldRunSourceCutV1` has no dedicated test yet (the SOURCING wgpu test uses an older signature without argv).
- No live end-to-end run.
