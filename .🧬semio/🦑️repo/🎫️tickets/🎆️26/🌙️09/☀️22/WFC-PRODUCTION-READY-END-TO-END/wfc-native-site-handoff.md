# WFC native scoped site handoff

Read-only source inspection, 2026-12-28. This is a recipe, not evidence that the site or its components passed. The declared WFC site contribution names five variants (`bitmap,grid2d,wfc2d,grid3d,wfc3d`) and engines `surface,graph` in `✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json`.

The current native orchestrator accepts this exact Original shape, with the full managed digest from the successful component receipt, not a path or a shortened prefix:

```sh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo dev browser-site bitmap release --component-source=<64-lowercase-hex-source-digest>
```

The optional `--compiler-placement=repository` is a distinct explicitly selected supported placement; omit it for the default registered placement unless its owner evidence calls for it. `nativeBrowserSiteSelectionV1` admits only the exact command, profile and its schema-defined options. The orchestrator requires live repository/original/source/code roots, release mode and no `S_HUB_URL`; it verifies the managed snapshot's origin, root and digest. A selected cut causes exact pinned/live declared-component closure comparison, component describe on the cut, then acquisition of its frozen release lane. Model source provenance and descriptor pairs are held and rechecked. This does not claim that a component receipt on disk is usable unless the owner verifies it.

The single invocation's order is component describe and support generation; scoped local-site session; read selected held Vite inputs; publish Canvas asset generation; select and build registered browser engines sequentially; publish Infinite fonts; build Vite with held inputs and generation proofs. Surface and Graph are authored site engines and may be selected in this same invocation; Canvas and Infinite fonts are explicitly included. Flow is a registered available producer, but is selected only when the actual Vite artifact input set requests its matching owner/path; do not assume Flow is selected merely because the producer exists. The exact ordered producer IDs are determined by `nativeSiteToolSelectionV1` and held session inputs at execution, not by this read-only audit.

The command returns/logs `Local site bitmap: <destination>` only after `buildViteArtifact` succeeds; its returned string is `layout.output`, under managed Vite storage for owner `os-dev:local-site:bitmap:react`. The scoped generation receipts are used internally under invocation-bound custody and rechecked; the public command source shown here does not emit a standalone receipt containing an output directory. Take the returned destination from this exact successful invocation, not an old path or another receipt. The previously observed default-layout path `.cache/b/p/m/vite/release/ba966650185a55ee/out` is a locator only and does not prove this run.

The native pipeline builds the covering distribution; it does not itself publish the five-route site. Use the ordinary `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts publish` with the returned build directory, declared contribution, all five variants, and a ticket-generated candidate destination, as documented in `wfc-scoped-catalog-audit.md`. Use that package's actual `.semio-site.json` digest to pin acceptance.

On source-cut mismatch, missing or different source/model/descriptor/browser generation, invalid grant, or insufficient capacity, stop and retain the normal owner's diagnostic; refresh through the ordinary source/producer authority and repeat the exact held sequence when inputs and capacity align. Do not mix held and live cuts, relax receipt checks, invent a grant, copy browser products, or use stale output directories. No planner, build, test, or publication was run in this audit.
