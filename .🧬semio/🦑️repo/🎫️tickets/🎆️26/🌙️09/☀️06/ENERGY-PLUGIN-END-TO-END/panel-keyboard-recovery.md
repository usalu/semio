# Panel keyboard recovery

The panel and chrome tab bar both imported the missing keyboard-open module. The replacement records keyboard activation by tab and shell, focuses the opened panel body, and restores the corresponding tab after Escape. Pointer activation does not move focus. The source was created exclusively while the peer reader was still running.

The focused React Testing Library fixture passed both keyboard and pointer cases with Vitest and jsdom.
