# Gesture Policy Review

The five Norm component descriptors now carry their authored input audience and palette setting for 540 handle actions across 30 viewports. The [portable fixture](norm-handle-policy.json) passed against all five descriptors. An independent SQLite extraction checked the same 540 rows. A fresh Semio gateway passed 60 discovery calls for the affected windows, covering the excluded Escape binding and the retained camera control for each.

The SDK census described all 5,181 remaining agent capabilities, checked every owner filter and matched the catalog resource. Compared with the prior 5,691-row census, the 510 removed entries were all view capabilities owned by the five Norm plugins.

The BIM component descriptor now classifies all nine authored gesture keys as input and hides them from the command palette. Python and SQLite agreed with the [gesture fixture](bim-gesture-policy.json). The fresh gateway passed nine typed `NOT_FOUND` responses for those actions in the agent catalog.

The configured log has 42 gesture findings: nine BIM gesture routes, two process `dropStep` entries, one drawing `dropOnLayerTree`, and 30 norm Escape entries (15 variants, each editor and viewer). BIM is reviewed separately.

The norm Escape action is generated from the shared shortcut definitions in `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs`. The shortcut dispatcher maps CancelHandle to a handle Escape key event; the shell hook uses it to cancel an open handle change and return focus. It is raw input, not a document operation. The authored manifest now marks handle key and focus actions as input events. A viewport test checks Escape and an unrelated semantic camera action.

The process and demonstrator `dropStep` share the process3d implementation. Its named document, step, target, and position arguments produce a timeline move. The drawing `dropOnLayerTree` handler adds a layer kind or moves a named layer relative to a target; existing command-law tests exercise both branches. These are semantic operations and remain available. Neither classification relies on the spelling of an ID.

The focused viewport test was requested through `repo test-file`, but was skipped because no machine has managed Rust; zero tests ran. The runner also used a sealed snapshot that did not include unpromoted live changes. A language-neutral fixture and independent library comparison for this change remain outstanding.
