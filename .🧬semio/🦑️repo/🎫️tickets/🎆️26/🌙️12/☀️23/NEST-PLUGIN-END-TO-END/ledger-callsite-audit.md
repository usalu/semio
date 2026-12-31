# Ledger call-site audit

Read-only source scan of Rust files under framework and ✏️s. At scan time the known stale calls were three render_snapshot_or and three original_view_for calls in `🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs`, one of each in `🔌️plugin/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs`, and capture_original_view_for in `🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`. The owner agent is fixing those. The child authority is `child_composition.child_content_generation`.

No further stale calls were found in the scan. TimeTravelLedger calls ToolRunLedger overlay_or with committed snapshot and child generation; existing relevant test and reference-read calls pass the generation. The one-argument `tool_machines.overlay_or` and test `runtime.overlay_or` refer to ToolMachine, whose own API remains one argument. `poll_view_for` also remains one argument. This is source inspection, not a compile or semantic proof.
