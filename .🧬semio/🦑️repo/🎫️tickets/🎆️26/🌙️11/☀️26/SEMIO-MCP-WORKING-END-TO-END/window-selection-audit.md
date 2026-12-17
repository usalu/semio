# Window And Selection Audit

## Renderer reveal correctness

The gateway UI handler (`🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🖥️ui/🦀️.rs`, `ui_reveal_handler`) accepts any array of strings, sends `setPanelVisible` and `setPanelPath`, and reports success after both acknowledgements. React shell host `🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts` admits every command except invalid `openDialog`; its path application silently returns for an empty or unknown final tab ID, disregards the supplied anchor and earlier path elements, and resolves a tab by its ID anywhere in the dock. Consequently a successful response can correspond to no reveal or a reveal at a different anchor. `ui_focus` similarly dispatches the supplied ID without host admission checking. The host command port calls apply only after a successful result (`🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`).

The shared shell-update fixture has one valid path and tests frame lifecycle rather than dock effects. MCP end-to-end contains an empty path case but does not establish a successful actual-renderer reveal. WGPU decoder explicitly rejects an empty path (`🔗️AgentBridge/🧪️tests/🔬️wgpu-unit/🦀️.rs`); React accepts it, so behavior diverges.

## State projection

`semio://ui/selection` intentionally reports shell selected conflict, active window and tool, not per-artifact selections; those live in app-instance state. `semio://window` enumerates `extraWindows`. `full_shell_state` projects only a full frame. Bridge session replaces the previous full snapshot when a patch arrives (`🌉️mcp/🧵️bridge/🪢️session/🤝️handle/🦀️.rs`), so UI resources become unavailable after a patch even when a baseline was received. Current React bridge sends full snapshots (`🔗️AgentBridge/🟢️shared/🟦️.tsx`), limiting immediate impact. Existing bridge tests cover full frame storage and patch codec, not baseline-plus-patch projection.
