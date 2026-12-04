# Flow node-graph test-file routing

The Flow node-graph test is compiled by `semio-s-artifact-flow-flow-unit-tests-2`, through its unconditional explicit mirror module and nested inline modules with explicit `path = "."`. The former index and selector looked only at direct module paths and routed to a different nearest library.

The shared literal-module resolver now traverses explicit external modules and inline module paths in test context, caches parsed sources within each index/selection, skips non-test conditional paths, detects cycles, bounds traversal, refuses a bound overflow and reports multiple owners as ambiguous. Dynamic paths and ordinary non-explicit external modules are not followed. The index and selection use the same traversal.

The exact real `repo test-file --dry-run --json --` of the Flow node-graph unit test selected `semio-s-artifact-flow-flow-unit-tests-2 --lib`; measured process wall time was 0.295 seconds. This is a route proof, not a Cargo execution or a Flow test result.

The new neutral JSON fixture covers nested explicit inline paths, a cyclic reference, a feature condition and ambiguous owners. Its schema passed AJV; independent Python `tomllib` and path computation agreed with the two owner paths; the focused Bun law passed. Both existing Cargo selection and sibling-owner laws passed against their independent Python oracle (43 and 12 assertions), with the repo Python explicitly bound as `SEMIO_TEST_PYTHON_BINARY`. An initial unbound full-suite attempt resolved a system Python without `tomllib` and was stopped while the unrelated whole-repository census was running; it is not a successful full-suite result. No Cargo build was started.
