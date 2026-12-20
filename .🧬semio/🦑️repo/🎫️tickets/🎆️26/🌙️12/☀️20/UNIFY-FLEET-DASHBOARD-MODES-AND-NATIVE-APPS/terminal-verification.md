# Dashboard Terminal

The dashboard terminal runs snapshot refreshes and control requests on background threads. It refreshes live data every five seconds after each completed snapshot and retries transient failures at the same interval. The screen shows elapsed time for pending work and retains the latest successful data during failures. Selecting a historical timestamp replaces the live polling schedule.

The enhanced terminal preserves the input line through redraws, supports UTF-8 input and backspace, and restores terminal settings on normal exit. English and German localize the panel titles, status messages, and chart statistics. CPU and memory charts use a fixed 0–100 percent scale, and wattage scales to the displayed peak. Each chart includes a textual average, maximum, and sample count. The device count and paged device panel make fleet status available from the keyboard.

Set `SEMIO_DASHBOARD_TERMINAL=plain` for line-oriented output without ANSI escape sequences. This mode retains numerical statistics and displays the latest background snapshot when a command is submitted. The same mode applies to dumb terminals, terminals lacking supported input controls, and `NO_COLOR` sessions.

The `cancel` command or Ctrl+C at an empty enhanced prompt immediately pauses refreshes and discards the pending result. The bounded kernel operation drains in the background. `retry` requests a new snapshot when that operation finishes. Destructive controls still require confirmation, and running processes are stopped using their existing controls.

## Verification

- Two Rust tests passed for UTF-8 editing, suppression of terminal escape sequences, and preventing a cancelled response from replacing the visible state.
- The Python pseudo-terminal suite drove the macOS binary against a deterministic local HTTP endpoint. It verified that partly typed input survives a refresh, German charts expose numerical statistics, stale responses stay hidden after cancellation, automatic retry recovers an HTTP error, historical requests carry the selected timestamp, and the terminal accepts quit while an HTTP response is pending. It also checked that terminal settings are restored after quitting.
- A plain-mode pseudo-terminal run rendered numerical statistics, emitted no ANSI escapes, and exited normally.
- Isolated cross-target checks included tests and passed for Windows GNU and Linux GNU. Those terminal modes were type-checked without a native runtime session.
