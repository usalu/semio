# Forms native source admission

The first current inventory combined authored Rust and embedded fixture totals and marked three units over their apparent source limits. The admission counter measures them separately. The ticket inventory now uses the same authored source counters and embedded-data ceiling as native admission, and includes the explicit Cargo integration targets alongside the library targets.

The corrected diagnostics found zero over-limit targets for 23 targets on macOS, Linux and Windows, and for 21 libraries with `wasm32-wasip2` release configuration. These diagnostics use the workspace manifests and cfg-selected source closures. They do not execute the build graph, resolve the final compiler feature union, or establish native compile success.

| Configuration | Diagnostic receipt |
|---|---|
| macOS | `20261226T183427321Z-63571-40hy4d` |
| Linux | `20261226T183427302Z-63574-z9oyai` |
| Windows | `20261226T183427302Z-63572-tnbt8b` |
| WASI component release | `20261226T183427302Z-63573-wspfly` |

The nearest authored-line limit was the macOS diff test library with 3,911 of 4,000. The largest authored-byte total was the macOS `tests-3` library with 247,694 of 262,144. The browser library totals were lower. The exact authored and embedded breakdown was checked in `20261226T183434296Z-65070-3pusp6`.

The explicit `editor-laws` target contains 49 detected test functions, with seven authored files and 104,070 bytes. The `retirement_law` target contains three detected test functions in one authored file. Both fit the macOS source policy in `20261226T183708995Z-2035-3xg7vy`. These counts describe the source and do not claim assertion execution.

The Results review found four test modules supplying fixture paths relative to their mounted source modules, although the fixture macro resolves relative to the owning Cargo manifest. Five fixture paths were corrected across the four modules. The normal native input scanner recognized all five files, and the edited source parsed with the installed tree-sitter Rust grammar. [Fixture discovery evidence](number-report.md)

After the Try address and diagnostic changes, the four current configuration inventories again reported zero source and embedded input violations. Their receipts are `20261226T185622880Z-72407-krozo2` for macOS, `20261226T185622878Z-72409-7g5wov` for Linux, `20261226T185623518Z-72410-opxuj8` for Windows, and `20261226T185622895Z-72408-4vg94n` for WASI. The ten changed Try Rust files parsed with the installed grammar in `20261226T185700268Z-80785-539h6x`. Native type checking and execution remain pending.
