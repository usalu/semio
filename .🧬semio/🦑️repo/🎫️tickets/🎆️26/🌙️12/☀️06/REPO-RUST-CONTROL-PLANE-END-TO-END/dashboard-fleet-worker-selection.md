# Fleet worker selection during live refresh

Fleet rows carry a worker identity. When the selected worker disappeared, the old projection fell back to the previous row number or the first result of an active filter. The exact frozen Rust reproduction selected `g1-m03` after `g1-m02` disappeared in run `20261216T054518628Z-51124-lae6gz`. Enter and Test on Worker use that selection.

The Fleet overview now holds the missing identity across passive updates. It selects the heading above the worker rows while waiting and restores the same worker if it returns before an explicit selection. Keyboard navigation, pointer selection, or a filter edit leaves the operator in control of the next worker. Returning from a worker detail view uses the same restoration. Heading selection permits normal cursor navigation and supplies no target to Enter or Test on Worker.

The neutral `worker-selection.json` covers six cases, including sorting, disappearance and return, repeated filtered updates and explicit keyboard, pointer and filter choices. The direct Rust probe uses the exact pane reconciliation and selection source. The frozen cut reproduced the defect and the corrected source passed all six cases in run `20261216T054604693Z-51901-8qjhyw`. The independent SQLite oracle reproduced every selected identity in run `20261216T054348560Z-49473-ovjmuh`.

The terminal law drives the genuine in-memory keyboard, pointer and fleet event handlers in English and German and checks that no launch or drill-down occurs while the saved worker is missing. The MCP run for that law and two related existing laws reached the correct package. It was blocked before compilation by the installed command's obsolete Cargo contract in run `20261216T054528911Z-51282-mda4r4`. No interactive terminal was launched.

Pinned Rustfmt parsed the three edited Rust files in run `20261216T054653299Z-52620-w80gf3`. The scoped Git whitespace check passed in `20261216T054641142Z-52476-c0d0p9`.

The full terminal core and controls were subsequently compiled with test support against the frozen release dependencies. The isolated run `20261216T060729918Z-81043-0d92sh` passed the new Fleet event law, the existing filter and drill restoration law, and the existing queued worker-test selection and cancellation law. It processed the real in-memory key, pointer and fleet update paths and did not open a terminal.

The Fleet selection and pointer sources and neutral fixture match the new held source cut `4b5bf3683536b23a578041a1bbb7d6ab26fa58d1515169faf8520b1c21dcd013` in `20261216T063450462Z-20855-9sp2qx`.
