
# Native bundle selection

The public bundle status filter previously recognized an open ticket’s file only if its path began with an at-sign. It now resolves file ownership through the physical, deepest matching bundle root. Open and closed selection in an isolated checkout matched an independent SQLite path query, including a similarly named sibling and a file no longer present.

The file-kind filter previously passed an empty extension set to a walker that rejected every file. The physical scan now treats an empty extension set as all file kinds, compiles ignore rules once per request and stops a bundle scan as soon as its result is known. The public fixture checked code inclusion, documentation inclusion and documentation exclusion. All 31 Rust codebase tests passed.

On the real checkout the optimized release returned 171 code-filtered records in 166 ms and six open records in 884 ms. The previous binary returned zero records in 4.286 s and 878 ms respectively. The number of open records varies with shared ticket activity.
