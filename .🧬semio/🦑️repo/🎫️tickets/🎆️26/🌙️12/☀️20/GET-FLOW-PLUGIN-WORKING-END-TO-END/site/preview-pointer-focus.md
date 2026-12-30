# Preview outline pointer focus

`SelectionOutlineV1` is the shared listbox used by the Flow drawing and world preview hosts. When its pager had focus, clicking a visible nonfocusable option changed selection and the held active row but did not move focus from the pager. Subsequent keyboard navigation therefore targeted the pager instead of the selected listbox. The option click now focuses the listbox without scrolling before holding and selecting the row.

The ticket test executes the live option handler and keyboard step functions, uses the Flow preview row fixture, JSDOM focus behavior, and SQLite as an independent action/selection oracle. It checks pager-to-listbox focus, the exact single selection action, and ArrowDown/Space from the clicked row. Before the fix `20261229T133245830Z-89789-b70mfi` failed because focus stayed outside the listbox. After the fix `20261229T133349385Z-91845-2cuuqx` passed: 1 test / 6 assertions.

A regression was also added to the maintained React component suite for the real pager, row, focus, and keyboard sequence. That suite and a real browser were not run in this scope because compilation and browser work were excluded while the compiler is active. No release-control or graph-writer code changed.

The maintained shared preview-listbox suite subsequently ran through the repository-managed lightweight Vitest entry and passed all eight tests alongside the three type-ahead tests (`20261229T215238607Z-95417-o33650`). The separate World3D Chrome fixture also passed preview focus and selection checks (`20261229T215608248Z-31304-rtdb82`). The actual assembled Flow site remains untested.
