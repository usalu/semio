# Keyboard tool and command routing proof

The React keyboard handler resolves the focused program and current mode, captures that program and the window mount before submitting a tool shortcut, and supplies the current tool generation. Escape explicitly clears the current program tool after giving its window utility precedence. Tool shortcuts are projected from the current mode; mode transitions retain the underlying program register as covered by mode-tool-register-current.md.

The input ledger captures program identity and mount, and the input funnel resolves a captured app-wide tool to its originating program even if focus changes. The command funnel resolves app-wide commands using program ownership and an explicit originating window when supplied.

Verification: Bun ran shortcut-capture.test.ts and captured-program.test.ts: 15 tests, 46 assertions passed. The former covers asynchronous focus changes, remounts, and document attachment; the latter covers app-wide tool ownership with multiple panes and app-wide command routing across primary and detached programs. The shortcut-capture tests compare mount liveness against SQLite. These are targeted routing tests, not a full browser end-to-end keyboard test. No additional web-side regression was reproduced in this pass. Native WGPU routing is owned separately.
