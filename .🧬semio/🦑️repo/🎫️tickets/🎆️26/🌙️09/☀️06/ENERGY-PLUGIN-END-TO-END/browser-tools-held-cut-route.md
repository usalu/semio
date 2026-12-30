# Browser tools held-cut route

No narrow safe command-line route was established for Graph, Editor or Surface.

- Browser-tools explicitly requires the caller's live checkout and constructs each owned producer with live owner and workspace. Its arguments select engine IDs only.
- The wasm repository policy resolves a verified run source from the invocation environment and maps owner paths into it. This alone does not issue or hold the managed registry source during wasm. The build calls prepareRepositoryWasmAdmissionV1 without its optional issued cut, and publication calls ownedSourceProductsRootV1 using the invocation environment.
- The Cargo registry storage owner provides withManagedCheckoutCargoRegistrySourceV1, which holds and rechecks a verified checkout in the registry source scope and requires an issued resource control. The browser-tools path does not enter that scope.
- A correct route must bind the managed checkout and issued control across the actual owned producer, pass the matching held cut through scheduler admission, preserve registry generation and source receipt checks, and explicitly select the live release artifact namespace. Passing a path or modifying the compiler root alone does not establish those guarantees.

No source files were changed, builds started, or packages promoted. This finding does not establish that a larger, fully tested change cannot implement the route.

## Issued authority boundary

The existing scheduler check is `wasmHeldSchedulerRootV1`, which calls `requireOwnedPlaygroundSourceCutControlV1`. That verifier requires the identical invocation and a descendant of the cut's issuing resource control. The `cuts` WeakMap in `🎛️commands/🛠️dev/📸️cut/🟦️.ts` is populated by the playground capture path and `withHeldRunSourceCutV1`; the latter admits only an authenticated WGPU playground request. Browser-tools is neither request. `withManagedCheckoutCargoRegistrySourceV1` instead provides verified root, origin and digest facts inside the registry scope; it does not issue the playground cut accepted by scheduler admission. A new browser-tools-specific issuer or a deliberate expansion of the existing authority and control lineage is required to meet the requested authentication contract. Under the instruction to stop if this would require inventing scope authority, no dependent code or schema was edited. Claims were inspected; no relevant local claims were seen, but the fleet claim view reported stale/offline, so this is not evidence that all fleet ownership is clear. Blocker `g1-m15-677` records the issue.

## Same-source selection across root invocations

The active component and browser-tools are independent root invocations. `holdRunSourceV1` verifies that a supplied root is a sealed managed checkout of the workspace and holds it; it does not prove which checkout a different running component selected. The managed registry callback likewise returns verified facts, not a cross-process grant from the component. Root `dev browser-tools` currently receives engine IDs and an invocation, with no authenticated component source grant. Issuing a new opaque in-process browser-engine capability from a user-selected path or digest would authenticate a managed snapshot but would not bind it to the component's selected checkout. The required same-source guarantee needs a common parent that owns both productions or an authenticated cross-process grant issued by the component run. The already-running component cannot retroactively be assumed to have issued such a grant. No source or schema changes were made.

## Managed engine implementation

The clarified independent-engine contract permits a canonical managed digest selected by the native Original, without requiring a grant from a separate component process. `repo dev browser-tools graph --component-source=<64-lowercase-hex-digest>` (also editor and surface, singly or in a unique selection) enters an engine-only asynchronous scope. The scope validates the exact live release invocation, checks the selected engine against the authored catalog, and holds the physical managed checkout through the existing Cargo registry source scope. The wasm policy maps the selected owner to that source, selects the live scheduler root, rejects inherited run/owned source environment selectors, and keeps the ordinary live products root. No playground authority was changed. Normal invocations continue through the existing route.

Focused `repo test-file` quick test passed seven tests with 59 assertions, including a real held checkout, AJV-independent schema validation, exact owner and invocation, foreign workspace, unknown digest, expired scope, frozen source mapping and live products root. This is not a production wasm build or complete end-to-end publication proof. A local `repo typecheck` was canceled after several minutes waiting for memory; it produced no result. No production build or promotion was started.

## Root admission correction

The first real launch exposed that the root browser birth selector accepted only the original engine ID array. It now shares the managed selector with the browser-tools producer; managed requests select release mode, and a conflicting prototype request is refused. The active root dispatcher imports this corrected browser-specific capability issuer. The separate older helper in `dev/🌱️birth/🟦️.ts` is not imported by the active root dispatcher. The command registry help now lists the digest option in English and German.

The focused root birth and browser-tools suites passed together (13 tests, 171 assertions), including the exact Graph digest request through `rootDevBrowserFreshCapabilitiesV1`, invalid digests, unsupported engines, duplicates, prototype conflict, held custody and independent schema oracle. No production build was started by this change.
