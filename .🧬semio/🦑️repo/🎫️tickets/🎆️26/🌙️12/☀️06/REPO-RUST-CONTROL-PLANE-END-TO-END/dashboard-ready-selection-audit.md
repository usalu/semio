# Overview session selection after readiness changes

The Overview places a clickable `OpenReady(session_id)` row directly below its session while a usable ready address exists. A subsequent daemon `SessionChanged` event updates the retained session and rebuilds those rows. If the task loses readiness or exits, its ready row leaves the projection. The previous reconciliation searched for the selected row's exact action and then chose the prior position or first filtered result. Either fallback can move the selection to a different task. Stop, Kill, Restart and Enter route through that new selection.

The Overview now recovers the same visible `Session(session_id)` when the selected ready action disappears. An exact action match retains priority when the ready action remains visible. The change needs no new labels, daemon commands, events, or selection state. A completely filtered or removed session stays outside this slice because no visible row can preserve that identity. Removal during daemon history pruning or a second client's explicit forget is a separate case with the same risk to the previous ordinal.

The neutral `ready-selection.json` covers exact selection retention, same-session recovery when another session occupies the prior position or first filtered result, and absence from the visible projection. SQLite reproduced all five expectations in `20261216T065239773Z-44066-kxa4po`. The exact Rust selection helper reproduced those results in `20261216T065239780Z-44064-2o32vf`. The same test mounted the old selection expression from frozen source `3e96b667587b` and confirmed it lost the selected identity in both ready-row removal cases. The scope's whitespace check passed in `20261216T065239774Z-44065-yacbc2`.

The bilingual real terminal event law selects a ready row, applies daemon updates, then checks that the next StopRun still targets the originally selected task and its process incarnation. It is staged in the terminal fixture driver pending matching release dependencies. The implemented pane change was made after the `3e96b667587b` release capture and leaves that held candidate unchanged.

Pinned Rustfmt parsed the final pane and terminal law source in `20261216T070137841Z-60492-2ogwwm`.

The linked terminal handler suite passed the bilingual ready-child disappearance case and confirmed that StopRun names the original session, PID, and starting time. All four in-memory task-action tests passed in run `20261216T074504691Z-44508-xrle3c` against q0571dd release dependencies.
