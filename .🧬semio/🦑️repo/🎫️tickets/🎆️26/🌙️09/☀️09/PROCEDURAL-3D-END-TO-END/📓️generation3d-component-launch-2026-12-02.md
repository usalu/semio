# Generation3d Component Closure Launcher

`generation3d-component-launch.ts` is a ticket-local owner that uses the actual issued script invocation and compiler control, the canonical Cargo network and published-emitter pin decoder, and `buildComponentClosureV1` with browser facet and default warm generation. It selects `playgroundComponentClosureV1("generation3d", "full")` from the actual runtime catalog; it does not invent a smaller set, construct artifacts or issue receipts itself. The current separately observed catalog selected 13 components; the exact set is resolved at execution time. Catalog readiness and freshness remain the caller's responsibility, as this helper does not run the playground owner's catalog generation or activation.

From the repository root, after verifying the published emitter's three digests and obtaining capacity admission:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
PIN='<binarySha256>:<receiptSha256>:<indexSha256>'
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo tools exec bun -- "$T/native-launch.ts" . repo "$T/generation3d-component-launch.ts" generation3d --published-emitter "$PIN"
```

The pin is required and restricted by the canonical decoder to the issued prototype mode and supported host platform. It selects a published identity; the actual driver must validate the published emitter. This command can invoke substantial managed compilation, publication and canonical storage recovery. It does not activate or serve the playground. Check resulting receipts, source freshness and browser evidence separately. The retained raw requester capture is unaffected by this helper.

The focused Bun test began red with the new entrypoint absent, then passed six argument, digest, mode and platform assertions. A real `native-launch.ts` envelope with an invalid pin reached the registered `generation3d` command and the canonical decoder, which rejected it before driver import or compilation. The first test attempt eagerly imported the driver and was interrupted during import; moving the driver import after pin validation made the pure test complete in about one second. No actual build, publication, activation, browser or running session was started or modified.

## Scheduled full closure

The repository catalog reader requires `SEMIO_PLUGIN_CATALOG`. The current generated projection at `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` passed that reader, resolved the Generation3d editor, and the canonical closure algorithm returned 13 components. The actual launch sets the catalog path, uses `SEMIO_OFFLOAD=never`, and runs under a 768 MB scheduler estimate plus 768 MB host admission. The emitter binary, receipt and index were rehashed and match the supplied pin.

Live execution handle 59991, scheduler key `procedural-canonical-full-closure`, log `🗑️generated/codex-components-2026-12-01/canonical-full-closure-2026-12-02.log`. It is queued in the top tier behind the earlier canonical renderer and ahead of standalone WGPU bindgen. No source receipt has been emitted by this run yet.

## Full closure moved to host admission

The browser-only wire-rewrite diagnostic was cancelled while it was waiting for host memory, before any Chromium launch. The scheduler slot now runs the full canonical closure command and its separate 768 MB host request is live. Host swap activity still blocks admission. The requester Cargo build, open-only layout control, canonical WGPU renderer, and standalone WGPU fallback remain active. The canonical WGPU renderer retains priority over its fallback for the next eligible slot.

## Canonical driver memory retry

Execution 59991 passed host admission and reached the actual component driver. The scheduler watchdog stopped its startup at an 848 MB observation against the 768 MB limit, before any completed publication. The same canonical command was requeued with 3,328 MB in both the scheduler and host governor, using the same verified emitter and full catalog. New handle 74614; output `🗑️generated/codex-components-2026-12-01/canonical-full-closure-3328-2026-12-02.log`.

## Terminal retry and requester recovery

The 3,328 MB full-closure retry ended with memoryUnreachable. The capacity gate observed at most 1,165 MB possible above the 2,048 MB host floor during the terminal window. No canonical package was published. WGPU bindgen also still requires a host able to admit its 6,144 MB reservation. No lower-memory canonical bindgen run has succeeded, and the fleet status command showed no active offload during the latest check.

The standalone managed requester Cargo run succeeded. Its lane was removed, but the exact artifact was recovered from the unit CAS, verified, materialized and installed as a diagnostic under the ticket. That does not supply the canonical source witnesses required by either browser acceptance job. See [the requester recovery](requester-component-cas-recovery.md) and [the example action comparison](📓️example-command-ownership-2026-12-02.md).

## Post-fix closure attempt

The same canonical launcher and emitter pin were queued against the fixed route with a 4,096 MB scheduler limit and a separate 1,536 MB initial host admission. The smaller initial grant covers the previously observed 848 MB driver startup while allowing the issued compiler to seek more host admission when needed. This is a new bounded attempt at the declared closure, with no browser or canonical output asserted. Log: canonical-full-closure-post-route-2026-12-02.log under the ticket’s generated component directory.

## Scheduler handoff

The reduced-startup closure attempt stayed in host admission for more than seven minutes and emitted no build work. It was cancelled to release the scheduler slot. The post-fix requester moved into managed Cargo, and lane pa8a840 is publishing Rust units. The first app-command comparison then hit a shared tool export mismatch before running Node. The export is present in the current live source and the 1,024 MB retry reached host admission. No end-to-end pass or canonical publication is established by these checks.
