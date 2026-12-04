# Connected PDF Owner

From the workspace root, after the connected PDF activation assets have been prepared, run:

```sh
PDF_CONNECTED_COMPONENT_PROOF=/absolute/path/to/verified-components.json SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_SOURCE_SNAPSHOT_MODE=on repo --tool=semio exec --projects=os-hub -- repo '../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/connected-pdf-owner.ts' run
```

For the authentication-only probe, append `--auth-only`. The path is relative to the Hub project directory selected by `repo exec`. The normal run consumes the existing `🗑️generated/connected-activation-root` file and produces the runner's evidence under the ticket's `🗑️generated` directory. The managed task passes the original build caller and repository provider designations; direct `repo ./.../connected-pdf-owner.ts` lacks that authority and is refused.

The full entrypoint builds the agent gateway through its canonical MCP owner and acquires the exact published executable for the live journey. It passes that path as `SEMIO_OS_MCP_BIN` to the runner and retains the publication through close. The authentication-only path skips the gateway. The entrypoint also builds and retains the canonical Hub executable, materializes the selected Stdio, PDF, GIS and Space catalog, validates and publishes it, and awaits the existing isolated runner inside the host task and catalog receipt lifetimes. It passes the retained executable and data root through the runner's environment. Build, publication and runner failures propagate; cancellation reaches the owned runner process tree, and the ownership callbacks settle before releasing their leases. The runner is responsible for closing its isolated Hub and browser processes.

For a no-build authority check, replace the final `run` above with `check-authority`. It checks the original native caller and loads the repository's Cargo admission, Cargo workspace and artifact staging providers without invoking them. The managed check accepted all providers and reported execution of the single Hub task. The outer command held its lease after task completion and was interrupted to release memory for the native PDF regression. The log is `🗑️generated/connected-owner-authority-2026-12-01.log`. The real build and connected journey still need to run.

## Release and source authority

The selected catalog requests release components. The outer `SEMIO_BUILD_MODE=release` supplies the original caller authority: `--configuration=release` is only resolved for `run`, `run-many`, `affected` and `cargo`, not `exec`. `SEMIO_OFFLOAD=never` disables remote compilation and `SEMIO_UNIT_CACHE_REMOTE=off` disables the remote unit-cache tier. The latter is necessary even when a fleet cache endpoint is discoverable locally.

`SEMIO_SOURCE_SNAPSHOT_MODE=on` does not freeze this outer `exec`: the snapshot policy has no `exec` route. Cargo entered through the owner provider must be evaluated against its actual issued `sourceRoot` and retained producer observations; do not claim a single frozen snapshot merely from the environment variable. Avoid overlapping the owner build with source edits or another active compiler. Wait for the combined native work and its resulting source changes to settle before starting.

The full runner reads `🗑️generated/connected-activation-root` after materialization and authentication. That file was absent at this preflight. Prepare the fresh prototype activation before the owner reaches the browser phase. The Vite host explicitly sets `SEMIO_BUILD_MODE=prototype` and `mode: prototype`; its independently verified activation remains separate from the release catalog. The current owner has no pause between catalog publication and running the browser; `--auth-only` skips activation but returns from the owner and does not retain its private catalog for a later full run.

`readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode` is available on both validated original caller variants. An early equality check against `release` can produce a clear refusal before the long build; the fresh component producer already enforces that the requested release profile matches this authority. Such a guard does not validate the source snapshot or activation assets.

The selected descriptors passed the prior preflight; the prior shipped receipt preflight found none of the four Stdio, PDF, GIS and Space release deliverables. The materialized owner does not call that shipped-deliverable preflight: it produces and validates each fresh release component and its emitter/compiler provenance in its retained callback. It may still fail on compiler, descriptor, dependency, capacity, or provenance admission; the receipt absence alone does not establish a block in this owner route.

The full run requires `PDF_CONNECTED_COMPONENT_PROOF` to point to the verified PDF browser receipt. The owner resolves the published activation once and compares its PDF files with that receipt before building anything. It retains the selected activation path through Hub and catalog custody so a later pointer update cannot select a different candidate. The `check-authority` and `--auth-only` routes do not need that browser proof.

## Current graph route

The managed task accepts current graph policy and forwards it to its invocation reader and resident slice worker. A generation test establishes that a matching existing sealed generation is served without waiting for a builder; a missing generation or mismatched implementation identity causes a cold build. The current-read fast entry explicitly covers graph and show, not exec. Managed task execution still requires the planned graph, Rust selection and pinned graph artifact, so current is not a graph-independent owner route and does not guarantee avoidance of resident handover. Direct script probes were reported to refuse missing Original authority. The registered-tool light runner is for short tool queries and is not established as issuing this authority. No release, graph or compiler was launched for this audit.
