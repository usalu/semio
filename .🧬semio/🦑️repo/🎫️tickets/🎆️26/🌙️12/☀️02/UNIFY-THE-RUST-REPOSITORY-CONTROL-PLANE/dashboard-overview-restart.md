# Dashboard Restart From Tasks

A finished check was visible as `exited · exit 3` in Tasks, but its configured restart chord was absent. The baseline pseudo-terminal showed a connected daemon and the selected exited row while waiting four seconds for a restart hint. The native output pane already supported the restart operation.

The Tasks footer now gives the configured restart chord priority for a selected terminal session while the daemon is connected and its state has reconciled. The same keymap resolves labels and dispatch, including custom bindings. The pending and running rows retain their Stop action. The existing supervisor restarts the command under the same session and keeps its output history.

The language-neutral fixture launches the real declared check, sees exit code 3, selects its row and uses the customized `Ctrl+B G` chord shown at 80 columns. It requires a later start time under the same session, the same exit code, and exactly two matching receipts in the journal and the reopened terminal view. The macOS standalone executable `eb9882dac7e6daf02568cc67e9da1971c4900a7bae9c73876753a0d3097f83dd` passed both English and German. The repeated receipt and its view were verified 200 ms and 198 ms after the restart key. The focused run took 3.44 seconds. Ajv validated the fixture and the independent source-contract suite passed 17 assertions.

The terminal-journey source check also exercises the runtime fixture-directory binding used by the relocated guest. Its Rust probe resolves the actual fixture from the supplied directory while running with a different working directory.

The same macOS executable passed all 48 PTY journeys in 145.93 seconds. The restart journey repeated in 151 ms in English and 145 ms in German within that suite. The current portable journey code cross-checked under Linux ARM64 musl and Windows x64 GNU. The previously queued Linux-kernel receipt suite and installed stable catalogue check were left in the normal scheduler. Neither had begun execution when this report was recorded.
