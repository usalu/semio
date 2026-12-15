# WGPU Tool Runs Activation Scope

The application builder declares panel `framework.panel.toolRun` with body `framework.body.toolRun`. Active-tool changes and utility changes both call `DocumentState::activation_refresh_scope`; it now looks up that declared panel among flattened leaves and refreshes its body. The action dispatcher merges the resulting host scope with `result.ui_scope`, so guest-requested bodies remain intact. Absent declarations add no body and other panels remain untouched.

A focused owning Rust regression covers tool activation, utility scope, unrelated panel exclusion and guest-scope union. It has not been compiled. A language-neutral ticket fixture was checked independently by SQLite (2/2). A 256 MiB source-extracted Rust probe was requested but the governor reported insufficient headroom and the still-waiting request was canceled to preserve the renderer build; it was not run.

A second attempt at the 256 MiB source-extracted Rust probe while strict Chrome was active was also not admitted: the native gate reported 1,897 MiB short with Chrome holding a 2,048 MiB reservation. The waiting probe was canceled; no compile or execution occurred. The later verified stock renderer build compiled the production scope, and strict Chrome observed Ready Start, as reported by the parent.

After Chrome released its reservation, the repository admitted the isolated source-extracted Rust probe at 256 MiB and its execution at 64 MiB. Both commands exited successfully. The extracted production scope returned exactly `framework.body.toolRun|window.main`, agreeing with the fixture and excluding the unrelated panel. The separate owning native test suite was outside this isolated run.
