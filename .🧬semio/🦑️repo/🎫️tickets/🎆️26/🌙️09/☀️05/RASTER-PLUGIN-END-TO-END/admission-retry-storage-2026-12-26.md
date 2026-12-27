# Admission retry and compiler storage

Run `wjFtGG5` reports Cargo status 101 with 822 compiled and zero failed units. Its Cargo diagnostics explicitly say the pass ended only on admission wait and the build runs again. The original process subsequently entered a compiler-writer headroom wait; the operator cancelled that wait. There is no evidence here of a failed tempfail classifier.

The component driver constructs typed admission evidence when its Cargo scan is tempfail-only; `🎟️admission/🔁️tempfail/🟦️.ts` retries that typed failure after bounded exponential pauses, with no attempt-count limit, until success, a different failure, or cancellation. The retry contains a fresh component pass, so previous scopes settle before the next attempt. This retry count policy is distinct from the separate compiler-image headroom wait deadline in `💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧬️schema/🔣️.json`.

Registry synchronization is conditional: `🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts` attempts a validated ready receipt, fetched receipt, or transient checksum/source proof under registry reader custody. A hit skips fetching; a miss takes compiler writer custody before a guarded fetch/repair and rechecks the result. The failed attempt's previous custody is not itself proof that bytes stayed unchanged after release. `CARGO_NET_OFFLINE` causes the fetch request to use `--offline`; it does not automatically grant a valid ready receipt or guarantee a hit.

Independently, actual compile writes use `withCompilerWorkspaceSharedWriteV1` in `compiler` mode, which requires the full current workspace allocation as physical headroom. The lower metadata-only requirement for `offline-workspace-lock` applies to the dedicated offline lock-resolution route, not every offline compile. The published resource name `repo:compiler-writer:headroom` is shared by these admission paths and does not by itself identify which caller waited; the report does not prove a redundant fetch. Consequently neither automatic offline conversion nor a headroom bypass is justified from this run.

Read-only inspection only; no policy edits, builds, or tests were performed.
