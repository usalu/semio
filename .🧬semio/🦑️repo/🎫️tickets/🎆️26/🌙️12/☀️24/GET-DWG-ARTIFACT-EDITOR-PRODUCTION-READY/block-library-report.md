# Drawing block library

The Drawing panel now searches named blocks case-insensitively and displays five matching entries at a time. Every visible entry keeps its preview and insert, rename and delete controls. The page resets when the query or document changes. The selected page clamps when the result set shrinks. The query and page are editor session state and do not change the DWG.

The language-neutral fixture covers the first and later pages, a page beyond the end, mixed-case searches across the full list and an empty result. The Node SQLite oracle passed all five cases in repo run `20261227T001915693Z-21188-8q6s6i`. The two Rust panel and interaction regressions were merged into the queued editor test build in session 71820. Browser verification awaits the DWG origin.

The Insert selector now shares the library search and page. When the current block lies outside the visible page, it remains visible as the selected choice. The neutral fixture exercises a block beyond the former 32-choice ceiling and confirms the existing selection remains available. SQLite passed this case and all five original page cases in repo run `20261227T003002925Z-67051-ds2fpa`. The native fixture checks the actual picker in both languages and awaits the editor test run in session 76774.
