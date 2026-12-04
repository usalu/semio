# Direct Requester Diagnostic — 2026-12-03

The direct probe can invoke the real installed Math and BRep bridges and send their exact returned Pack pages through the real requester's completion event. It can drain typed pages and acknowledge operation and UI receipts. It is diagnostic only: the recovered requester core is the earlier b90 candidate and predates the later insertion repair, and a direct actor is not mounted browser acceptance.

The ticket-only harness now accepts an app-addressed `setActiveExample` after an idle open. The older candidate is known to trap on the action-addressed route; the prior app-addressed control emitted a typed `load-operation-document`, which the existing archive capture missed. `requesterArchiveEffect` filters only `load-document` and `load-operation-document`, then uses the existing `wireEffectToFriendly` implementation for actual normalization and origin validation. The harness keeps the emitted bytes and origin and requires that an attributed effect name this instance and an observed completed operation before replay. The existing native archive host supplies the subsequent admission and acknowledgment protocol. A fixture over the framework's own two attributed document effects checks exact bytes, u64 identity, malformed-origin rejection and unrelated-effect filtering: one Bun test and six assertions passed. The requester probe bundles successfully for Node; Node v24.15.0 exposes `WebAssembly.Suspending` with `--experimental-wasm-jspi`.

`SEMIO_NODE_PROBE_CAPTURE_PACK=1` logs each actual tessellation reply Pack as base64 alongside its request id and outcome, preserving the bytes subsequently delivered to the guest. `SEMIO_NODE_PROBE_REQUIRE_TESSELLATION=1` refuses an idle result before two successful tessellation replies. Empty queued acknowledgments and ticks are required for an idle return. The log still needs review of typed operation completions, latches and patches; idle plus two deliveries alone is not proof of cache commit or rendered geometry. This new combined route has not been run.

The following remaining captures are needed for the exact browser-view ingress route: `tick-open.json`, `tick-surface.json`, `tick-ingress-1.json` in one directory. The old retained captures were not present in the ticket generated tree. `react-journey-probe.mjs` supports `SEMIO_PROBE_CAPTURE_TICK=1`: it records actual worker open, surface binding and encoded Pack view state, and exact tick command pages under its output directory. That requires a mounted browser run; no lower-memory capture has been demonstrated. `🐍️shell-boot-probe.mjs` itself requires a previously supplied encoded view-state payload and is not an independent source of the missing real capture. The direct requester-only addressed control was admitted at 1,024 MB; the peak with both live extension actors is unmeasured, so no smaller safe reservation can be claimed.

The React journey also supports `SEMIO_PROBE_CAPTURE_TICK_ONLY=1`. The branch closes Chromium after the captured startup and tick name the same procedural actor and the surface and tick name the same instance, without waiting for the geometry gate. Its syntax and four capture identity cases passed. During a later source preflight the surface refresh anchor no longer matched. The capture now records the actual encoded refresh Pack from the current route, including its tree-window requests. The injected source matched exactly one anchor and parsed for each of the open, surface and tick hooks. The route has not been mounted with these hooks. Use a unique label and the existing diagnostic runtime and browser reservation:

```sh
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en SEMIO_PROBE_CAPTURE_TICK_ONLY=1 repo capacity run --memory=1792 --cpu=1 -- repo tools exec --light python -- "$T/run-react-wire-dec03.py" tick-capture
```

The expected output directory is `🗑️generated/journey/diagnostic-wire-tick-capture`. The capture-only row is a diagnostic checkpoint and does not run the app journey assertions. It has not been mounted since this option was added.

Once an exact current capture is available and the scheduler can safely admit this diagnostic, the intended invocation from the repository root is:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
R="$PWD/$T/🗑️generated/dec03-wire/runtime/components/🌀️procedural"
S="$PWD/$T/🗑️generated/codex-components-2026-12-01/requester-wire-control-input.json"
P="$PWD/.cache/b/p/m/browser/prototype/runtime/react/generation3d/extensions"
C="$PWD/.cache/b/p/m/browser/prototype/sessions/generation3d/🔌️plugins.json"
SEMIO_NODE_PROBE_ADDRESSED_EXAMPLE=1 SEMIO_NODE_PROBE_ARCHIVES=1 SEMIO_NODE_PROBE_PROVIDERS="$P" SEMIO_NODE_PROBE_REGISTRY="$C" SEMIO_NODE_PROBE_SURFACE='<absolute captured tick-surface.json>' SEMIO_NODE_PROBE_CAPTURE_PACK=1 SEMIO_NODE_PROBE_REQUIRE_TESSELLATION=1 SEMIO_NODE_PROBE_CONTINUATIONS=20000 SEMIO_NODE_PROBE_SETUP_TURNS=20000 repo capacity run --memory=1792 --cpu=1 -- repo tools exec --light node -- --experimental-wasm-jspi "$PWD/$T/🗑️generated/requester-tessellation-diagnostic.mjs" "$R" "$S" integrated
```

This is a prepared diagnostic command, not a measured safe peak or a successful run. Rebuild the generated bundle from the current probe before invocation and rehash the candidate core and selected provider identities. The directory chosen above contains the 225,904,610-byte core with SHA-256 `b90b3bcd5215216a185b154d4ac2fd905a8d1bee3d1fbf98cde161c7b7c9bd3f` at this check. Direct actor sequence and captured view ownership still need live validation.
