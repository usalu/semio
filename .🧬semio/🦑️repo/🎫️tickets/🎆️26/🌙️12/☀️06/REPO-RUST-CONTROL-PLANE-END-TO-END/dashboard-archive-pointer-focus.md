# Dashboard task-history focus

Restoring hidden task panes schedules one focus move to the newest task when the final archive page arrives. Keyboard window navigation already cancels the pending move. An operator clicking the task pane they are already monitoring gets no WindowFocus event from the TUI engine because the focused window did not change. The final archive page could then take keyboard focus away from that pane.

A pointer-down that actually hits a dashboard window now cancels the delayed focus move. A click outside the dashboard windows and an unattended restore keep the automatic focus. Pointer dispatch, terminal input, and saved output continue through their existing routes.

The mounted headless test and neutral fixture cover unattended restore, a click on the focused task pane, and a click outside. An independent SQLite statement reproduced all three expected rows. A controlled source-order check reproduced the stale focus move before the edit and confirmed each expected route after it. The Rust test was added to the existing terminal unit suite and has not run. No compiler or dashboard process was launched.
