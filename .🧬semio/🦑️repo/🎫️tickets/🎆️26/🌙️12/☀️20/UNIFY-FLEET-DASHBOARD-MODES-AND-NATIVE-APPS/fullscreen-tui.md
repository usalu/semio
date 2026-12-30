# Full-screen dashboard verification

The interactive mode uses the dashboard kernel and Semio terminal text measurement. The terminal switches to its alternate screen and restores pointer tracking, paste mode, cursor visibility and terminal settings on normal exit. Plain output is available with SEMIO_DASHBOARD_TERMINAL=plain.

The native build path was used after the shared runner stalled. The macOS dashboard build succeeded. All 71 console tests passed. The fullscreen-pty.py fixture uses a real pseudo-terminal, a private mock HTTP service and pyte to verify the rendered screen. It covers selection, inversion, resizing, sorting, folding, context actions, prompts, process termination, development server requests, historical restrictions, narrow layouts and restoration. The terminal-pty.py fixture checks delayed replies, cancellation, failure recovery, German statistics, history, quick exit and plain mode. Control requests went to the fixture only.

The read-only live check covers overview, outlets, worker activity, packages, focused dependencies, the layered dependency diagram and return to the fleet. The shared web endpoint and a separate Terminal window run the built executable. The codebase view waits for the kernel's repository scan on a cold fetch. The controls remain available while that request is pending.

## Interactive graph and pointer verification

The updated launcher opens the layered package graph. The live codebase response contained 5,840 projects and 17,987 dependency links at inspection. The 120 × 30 pseudo-terminal check verified that the selected package, adjacent boxes and directed connections rendered. A separate live window on the same Mac entered interactive terminal mode. Full and focused graph views, topology, codebase and overview loaded successfully.

The pyte fixture checked motion reporting, non-selecting row and sample previews, a header menu that opens without sorting, item hover, outside dismissal, Shift-F10, node context menus, rectangular selection, inversion and column-filtered graph results. The screen renderer updates changed lines. The graph layout uses the kernel's strongly connected components to keep cycles together. Plot previews appear in the status bar.

Pointer motion and secondary clicks depend on terminal mouse reporting. Automated pointer tests used emulated input. No physical mouse was used. The topology layout is layered with a separate local-neighbor view. The web force simulation remains browser-specific. Layout and theme are session-local. Native Windows and Linux execution and exhaustive browser equivalence have not been verified.
