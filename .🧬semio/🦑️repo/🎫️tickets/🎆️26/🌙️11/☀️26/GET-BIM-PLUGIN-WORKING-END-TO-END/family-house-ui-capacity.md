# Family House Properties Summary Capacity

The observed `ui-node-list.admission` says a fixed `UiFixedList` push was refused; the message does not identify its caller. The no-selection Properties panel is a concrete family-house-specific candidate: it collected two fixed rows plus one for every populated entity kind in a single `ui_node_list`, whose schema limit is 32. The shipped Family House snapshot populates over 32 entity categories, while Demo House does not. This is a source and fixture diagnosis; no instrumented run has yet attributed the observed fault conclusively to this call.

The summary now uses the existing `TreeWindows` section and the same view-context window requests as other BIM panels, retaining all rows through paging rather than raising the global limit or truncating data. The real shipped snapshot drives a regression asserting the summary exceeds the fixed limit and every row is reachable across 16-row windows. Direct test callers pass unhosted windows; the live play app supplies its existing body-scoped windows.

No Rust build or test was started pending coordination. `repo limits` exited 1 solely because the recorded peak for `semio-s-artifact-bim-model-bim` is 2645 MB against the 1536 MB unit ceiling; the edited files themselves were not flagged.
