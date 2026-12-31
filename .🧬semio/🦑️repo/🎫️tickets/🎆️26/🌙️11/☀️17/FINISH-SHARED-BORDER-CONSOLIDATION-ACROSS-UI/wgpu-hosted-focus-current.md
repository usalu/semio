# Hosted focus-window routing

The WGPU focus-window action retains its validated program owner through dispatch. A hosted request can raise its mounted pane or use a declared fallback that the hosted pane presents. An unavailable hosted kind receives a refusal and leaves focus and primary topology alone. Dock synchronization preserves valid hosted focus when the same primary program remains open.

The native parity fixture covers a shared kind, a declared kind that the hosted pane does not present, an explicit fallback, and an undeclared kind. The ticket harness compiled the production Rust focus dispatcher and device selector with headless ports. An independent SQLite query agreed on all four outcomes. Syntax checks also passed for the dispatch and shell integration sources.

WGPU currently mounts a single native pane for the active hosted app. React can open another pane in the hosted workspace. Supporting new hosted panes on WGPU still requires a hosted dock topology and retained rendering for multiple leaves. The native integration test is authored and remains to be run.

## Hosted refresh failure before the retry fix

An earlier rewrite discarded the hosted session when its redraw failed. That retired the app tool generation and reset the next render to the default mode. The refresh now preserves the exact app's mode and tool while retiring the failed pane. The headless production check includes failure and recovery as well as a genuine owner change. See [Hosted refresh lifecycle](wgpu-hosted-refresh-current.md).
