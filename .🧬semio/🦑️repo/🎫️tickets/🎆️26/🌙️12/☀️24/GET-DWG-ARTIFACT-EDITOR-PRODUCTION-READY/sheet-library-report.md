# Paper-space layout navigation

The Drawing panel can now search all paper-space layout names and displays six matching rows in original tab order. Each row exposes open, rename, move left or right, and delete. Model space retains its own button. The filter and page belong to the editor session. They reset for a new drawing and make no DWG mutations.

The neutral fixture includes layouts entered out of tab order, a second and third page, a page beyond the end, a mixed-case search, and a query matching only model space. SQLite passed all five cases in repo run `20261227T002805790Z-58703-1xy5eh`. The two native panel and interaction regressions were routed to the editor library and queued in session 98765.

Seven affected Rust sources parsed successfully with the repository-installed Tree-sitter Rust grammar in run `20261227T003131922Z-74380-lljb1n`. The workspace diff checks passed in run `20261227T003023034Z-68740-1yoi83`. This is syntax evidence. Native compilation and browser interaction are still pending.

Removing the displayed sheet now resets its draft, selection, find result and framing before returning to model space. The same reset runs if a sheet disappears from a newer document revision. Deleting a different sheet leaves the current gesture intact. The neutral fixture covers active, inactive and externally removed sheets. SQLite verified all three transitions in repo run `20261227T003449041Z-90465-mh87qh`. The native interaction tests were selected in session 41483 and remain pending.
