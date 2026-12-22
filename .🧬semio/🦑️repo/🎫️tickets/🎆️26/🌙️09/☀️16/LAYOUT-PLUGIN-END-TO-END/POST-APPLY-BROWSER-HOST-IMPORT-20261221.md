# Post-apply browser host import

The generated materialization host and the actor-module browser host both now expose the WIT-required `postApplyEdgeContext` import. Without a protected source, both return -1; the actor-module host also applies its normal lifecycle check. This permits component instantiation without granting context authority.

The generated host regression failed first on the missing function, then passed all 10 tests and 53 assertions. The actor-module direct Bun smoke likewise failed before the change and passed for ordinary and sentinel indices afterward; corresponding assertions were added to its existing host-activation suite. The native guest runtime also currently returns -1, so a successful authenticated post-apply edge query still requires a genuine protected authority binding; this change does not claim that path works.

The protected Hub query explicitly requires `GuestRuntimes::Owned` and receives a Source-bound `OriginalHostLease`, so the generic Wasmtime -1 callback is not evidence about that route. The current lease trait carries actor, Source and epoch only. The owned interpreter import parser has no admitted match for either `original-query-actor` or `post-apply-edge-context`, so a guest call reaches its unsupported-import refusal. The prepared edge query has no live Hub Rust call site beyond its definition in the inspected tree. The protected Workspace producer and edge-context handoff therefore remain unproven; do not treat the browser host denial as an implementation of either authority.

## Owned query and segmented input handoff

The Source-bound query lease is projected through the owned interpreter and exposed for paid attachment to the guest runtime. The separate post-apply edge import remains denied without an authenticated edge owner. Segmented relay input now retains its original Source and immutable slice-list identity while using the existing paid Job wire encoder; its neutral fixture checks segmented bytes, source substitution, identity substitution and retirement. Rust syntax parsing passed; native execution is pending the shared build.
