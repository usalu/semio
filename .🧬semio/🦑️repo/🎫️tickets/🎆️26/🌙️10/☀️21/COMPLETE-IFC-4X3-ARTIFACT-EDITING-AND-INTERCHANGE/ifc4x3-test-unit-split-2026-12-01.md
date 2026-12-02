# IFC4x3 Test Unit Split — 2026-12-01

The active test unit has 5,807 of 4,000 allowed lines; the compiler source-size admission reports 275,105 of 262,144 bytes. The crate root assembles the production editor and template application, while `✏️editor/🦀️.rs` also includes `tests.rs` (1,131 lines), its receiving tests, render-work tests, a tree probe and thirteen guided-control modules. Moving only files without changing crate ownership does not reduce a compile unit.

Candidate: preserve every existing test body and its adjacent fixtures, but register two Cargo integration targets: editor behavior and render-work guidance. Each target has a small test-only harness importing the existing public editor and domain interfaces and the shared IFC details testkit. The tree probe remains test-only and local to the harness. Remove the corresponding test module declarations and imports from the production editor. No runtime API needs to be exposed. Keep the existing artifact-tree contract and demo unit tests in the library. Re-run the exact same tests and compare counts.

The runtime agent has completed its emitter and is building a pinned source snapshot; it agreed to test-only changes, preserving `examples()`. Its folder-wide claim currently prevents a narrow claim and has been requested for release. No compile has been started during the component build.

## Implemented split

Two explicitly named Cargo integration targets now load the existing editor behavior and render-work test modules through a shared test-only harness. The source test bodies, nested modules and fixtures remain in their original locations. The library editor retains its artifact-tree contract and the runtime agent's demo example. The harness imports the existing public editor and shared details test interfaces; no production API was added.

`repo limits` now reports 3,925 of 4,000 active library-test lines (near limit, 0 over), down from 5,807. This is a narrow 75-line margin and does not establish that either integration target compiles or that test counts are preserved. Native compilation and execution await the runtime agent's component build.

Static inventory: 39 behavior/receiving tests and 16 render/guidance tests remain referenced, 55 total. The three new harness paths are 175–179 bytes absolute.

## Handoff

The runtime component build reached about 471 of 820 units and remained active. After it finishes, run `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-ifc-4x3 --tests` and repair any compile or behavioral regressions. Confirm the two integration targets execute 39 and 16 tests and the library tests still execute; then rerun `repo limits` for the package. Until that succeeds the split is provisional and the ticket stays open.
