# Nest3D keyboard copy selection during a run

The `[` and `]` bindings dispatch `SelectStep`. It selects the next or previous authored copy from the bounded inventory, independent of committed and solver-preview placement order. It emits a selection presence mutation and an interaction-select effect, without a document, config, or transient gesture mutation. The existing behavior is appropriate during a solve, so no production dispatch behavior changed.

The language-neutral fixture now includes duplicate selection, stock boundary, wraparound and stale out-of-range keys. The native dispatch test runs all fixture cases with no run, a preview, an active Nest run and an active Fill run; the active cases keep a held transient copy, and assert only presence plus the selection interaction are emitted. The native test is present but has not been run through a workspace build.

The standalone extracts the real `step_copy` and selection dispatch arm, using lightweight mocked effects, and checks all 17 cases against an independent SQLite ordered-inventory reference in both idle and active stubs. It passed. The native source preflight read 43 crates without refusal; source preflight is not Rust type checking. The 3D workspace frozen Cargo metadata check passed previously. The hub frozen metadata process remains capacity-queued; no outcome is claimed.
