# Dashboard task-log revisit

Opening a task from Overview previously sent Subscribe even when the task pane was already displaying that session. The daemon handles Subscribe by starting a new replay at its retained log cursor. When ReplayStart arrives, the terminal resets the pane. That could interrupt an active search or scrollback review and replay the log again.

The terminal now remembers replay starts it observes for visible panes on its current connection. Revisiting a subscribed pane simply focuses it. A first reveal, a reopened pane, and a pane whose connection has dropped can request replay. Session removal and disconnect clear the corresponding replay evidence. The daemon and replay protocol are unchanged.

The neutral fixture includes first reveal, an open pane before, during and after replay, hidden reopen, reconnect, and offline behavior. The SQLite oracle independently agrees on the seven subscription decisions. The source probe checked daemon Subscribe and terminal reset behavior and compared the scoped client branches before and after the edit. The mounted headless Rust test remains unrun. No TUI or compiler was started.
