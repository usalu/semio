# Flow engine fleet and capacity audit — 2026-12-28 08:35 UTC

Read-only audit. No compiler, remote operation, collector, cancellation, or capacity change was started.

## Current canonical producer

The active held-cut engine log `🗑️generated/interim-fcd-flow-engine-retry.log` shows the browser-package producer compiling `wasm32-unknown-unknown` store units from the `fcd5b40dd5ba` source lane. At 08:35, compiler admission ended units with exit 75 to release Cargo locks; its owner announced automatic retry run 3, preserving finished units. The outer site-engine producer still reported running. This is a managed retry, not an observed successful publication or a demonstrated final failure. Earlier growth requests of 832–848 MiB waited and fell back to serial execution within the existing grant.

At 08:34:54 the repo capacity summary reported 3,326 MiB available, a 3,276 MiB floor, headroom −2,277 MiB, 19 grants and 8 waiting requests; the warden was guard/enforce. These are point-in-time values, not a forecast. The documented `repo capacity run --memory` reserves for its own new command; it does not attach growth to this existing producer. The producer's own admission broker is already requesting growth, so an extra grant would compete with reservations. Let its admitted requests progress as capacity returns. Do not alter the floor, kill peer work, or start a duplicate.

## Fleet route and the missing handoff

The repository operation catalog `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json` does register a signed remote `run` operation: one task, optional source mode and `--snapshot=sha256:<digest>`, with a requested memory budget. This is a real remote task facility, not merely raw Cargo, and worker availability does not prove that the held cut or its outputs are available there.

The remote client and worker, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts` and `../👷️worker/🟦️.ts`, explicitly accept the exact retainedSource request only for `dev process-matrix`. The `run` catalog entry has no output argument. Its generic result is not evidence that the remote browser-package publication and associated source/custody receipt can be returned into the already-running site's flow task. A digest argument alone does not demonstrate that the worker has the exact retained cut, the original task capability, or an adoption path to this consumer. No supported same-attempt remote publication handoff was proven.

The separate `cargo carried` schema at `../🧳️carried-source/🧬️schema/🔣️.json` sends a content-verified source projection and runs a Cargo command; it is not the canonical browser-package publisher. Cargo build artifact transfer verifies bytes but does not itself supply the browser package's producer and source custody. Previous ticket logs document a timed-out remote Cargo preparation; do not repeat it or substitute its raw Wasm for the package.

The engine log's sampled last 400 KiB had no `[offload]` or `[remote` lines; this is only an observation of that log window, not proof that no unit offload is enabled or will occur. Fleet host samples advertised some generic wasm/headroom capacity, but a worker's ready state, matching implementation, exact source and publication adoption all remain necessary. No remote test or new admission was attempted.

A future safe remote route would need an owned, exact held-cut transfer, the normal Flow task and canonical browser-package publication on the worker, and an authenticated adoption/return into the current site producer. Establish that complete contract before treating generic remote `run` as an acceleration. The present supported path is the existing producer's bounded automatic retry and growth admission.
