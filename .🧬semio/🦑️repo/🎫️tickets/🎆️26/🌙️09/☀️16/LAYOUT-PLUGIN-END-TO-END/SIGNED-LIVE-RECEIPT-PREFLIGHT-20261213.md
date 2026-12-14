# Signed Live Receipt Preflight — 2026-12-13

For owned cut `fcc573f5e0272a03529b162985ab60f8567489c1ce621eb57bfdbe3d87aa4a6a`, the activation owner path is `.cache/b/p/m/c/fcc573f5e0272a03529b162985ab60f8567489c1ce621eb57bfdbe3d87aa4a6a/browser/release/runtime/react/layout/activation/🔣️receipt.json`. It was absent at this read, so activation is not yet demonstrated.

The launcher's `withRepositoryTestArtifactsV1` creates a live diagnostics test-run owner; `repositoryTestArtifactPathV1(workspace, "signed-layout")` under that owner is printed as `[signed-layout-evidence] <directory>` and passed to the child as `SEMIO_SIGNED_LAYOUT_EVIDENCE_ROOT`. Use the directory emitted by this exact process, not a guessed run. The same owned pipe binds hello/start/hub-ready/layout-ready/complete to child PID, nonce and cut. Listener source and Hub origin must agree. Completion requires the complete frame followed by child exit status 0 and no signal; marker alone is not success.

After successful terminal, from checkout verify with:

`SEMIO_LANGUAGE=en repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/signed-layout-evidence-verify.mjs' '<emitted-evidence-directory>' fcc573f5e0272a03529b162985ab60f8567489c1ce621eb57bfdbe3d87aa4a6a '.cache/b/p/m/c/fcc573f5e0272a03529b162985ab60f8567489c1ce621eb57bfdbe3d87aa4a6a/browser/release/runtime/react/layout/activation/🔣️receipt.json' --require-original-samples --require-commit-witness`

The receipt must declare semio.dev.activation/v1, layout, release. Its compact JSON SHA-256 must equal both reports' activationSha256; reports must match expected source and complete. Verifier checks ordered original and pointer stages, actor identity, package close, actual PNG hashes/decoding, sampled fixture paint and required exact committed witness. A verifier pass does not replace the owned process terminal. Strong flags require producer support in this particular cut; failures are evidence, not a reason to weaken the gate.

If the automated route fails after a valid listener is actually reported, the ticket's `react-listener-wait.py` can watch a named ticket generated log, probe HTTP 200 and launch `browser-react-journey.mjs` against its Layout demo via repo-managed Bun. It is an alternate listener/journey smoke only, not a signed owned-fixture acceptance or substitute for the receipt/terminal. Do not start it during this read-only preflight.
