# BIM Cargo lock ownership and release status

## Lock planning

The WFC bitmap bridge was selected for DXF lock resolution through an unused workspace dependency declaration. The old owner collector visited 1,938 files. The revised stage planner visits 1,124 inputs including checkout configuration, retains every one of the 828 distinct source-less package names in the bridge's Cargo.lock, and excludes both reviewed BIM Cargo manifests. The bridge still has a real stdio DXF dependency. The [independent audit](bim-lock-frontier-audit.md) traces the paths and the exact readback in run `20270101T113639758Z-84369-fob66k` checks the final planner entry point. The comparison is by package name and manifest path. It does not replace a fresh Cargo resolution.

The [stage owner collector](../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts) follows the workspace dependency alias a package actually inherits. It honors explicit package owners, preserves target, build and development paths, and retains checkout Cargo configuration, included files and override manifests. Missing path manifests stay visible to the stage plan. An invalid declared owner or inherited alias fails with the offending input. The [Cargo workspace documentation](https://doc.rust-lang.org/cargo/reference/workspaces.html) covers explicit owners and dependency inheritance. The [Cargo configuration documentation](https://doc.rust-lang.org/cargo/reference/config.html#config-relative-paths) covers configuration and its path rules.

The optimization applies to planned lock owners. The TypeScript and Rust V1 receipt readers and writers use their established collector. Changing that contract needs a coordinated transition, as described in the [receipt parity audit](bim-lock-receipt-parity.md).

Source-only lock batches still compare live and overlay manifest inventories, verify the input receipts at publication, and issue a checked lock receipt. They omit owner scanning when no Cargo manifest changed and there is no stale-lock sweep. The regression case places a broken inherited declaration in an unrelated workspace. It reproduced excess traversal at `20270101T113434196Z-81620-b04dyp`.

The isolated Cargo differential command waited for host admission until its 50-second cancellation at `20270101T113139966Z-78392-smvumx`. It generated no Cargo lock. The SQLite reachability oracle and the existing actual locked bridge package inventory provide independent checks of the work that could run.

## Release state

The live r09 source process `20270101T045909792Z-88579-e77rvy` still uses its existing workspace plan. The Cargo child `20270101T105841690Z-38413-ips8zy` was waiting for memory at workspace 13 of 254 and the successor watcher `20270101T105903913Z-38896-jiv6v3` was live. Run `20270101T113727636Z-85172-xnk5ji` verified those processes. The release ticket contains only the initial and 1625 source receipts. A final build and Pages install are still pending. Read-only checkout status `20270101T113742596Z-85411-oo3a2v` was clean.

The [unselected IFC L-turn review](bim-ifc-lturn-unselected-review-1126.md) preserves the Sheet-inclusive review with 114 paths and two new IFC fixtures. Independent review verification passed. The [mounted stair proof](bim-ifc-lturn-scope.md) now checks the saved native model after reopening in English and German. The source checks passed and actual browser runs remain pending. The [Sheet owner retirement stage](bim-sheet-request-owner-close.md) adds paid cleanup and stays gated until native integration and tests.

## Verification

- Production stage-planner probe 20270101T113907636Z-87534-btiqm7 computed 1,124 inputs for the exact bitmap bridge. Either reviewed DXF manifest change selects zero instances of that bridge. A change to the bridge's own manifest selects it exactly once.
- Focused run 20270101T113844964Z-87028-wgq18u passed 21 tests across five suites. It covers the SQLite dependency graph, explicit owner under a nearer workspace, inherited Cargo configuration and includes, missing inputs, the neutral lock batch, and the staged release and feature checks.
- Disposable Pages rehearsal 20270101T113742588Z-85410-b6bfho passed tamper refusal, recovery and all ten staged entries. The broad regression run 20270101T113742606Z-85409-wdtadg is still live. The memory warden suspended its Bun worker 85427 during the browser capsule tests. No result has been counted from the suspended suite.
