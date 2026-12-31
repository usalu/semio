# Hosted refresh lifecycle

A successful redraw of an unchanged hosted pane keeps its program mounted. Previously the refresh cleared the mounted session before rendering, which also retired the app tool generation and outstanding window scopes. A failed redraw now retires the pane and preserves the same program's mode and tool for a retry. The hosted focus alias requires a mounted pane. Replacing the program or closing it retires the program's registers. A new pane of the same program gets its own initial utility and keeps the program's mode and tool.

The headless harness compiles the production hosted refresh block and controls render, document, and utility ports. The Rust execution and an independent SQLite query agreed on the five redraw, pane replacement, program replacement, render failure with a successful retry, and close cases. The native mode harness separately verifies that an empty hosted roster cannot claim the focus alias. The full native renderer remains to be verified.

The same harness failed the unchanged hosted redraw case against the earlier indexed implementation.
