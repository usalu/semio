# Native C and C++ Unit DAG

`repo units run --for=cpp` uses the selected checkout's public CMake planner through the same registered executable. The existing provider chooses and admits CMake, Ninja, and the compiler observations. Its bounded unit graph is checked against the shared schema, including unique units and sources, dependency targets, interface availability, and acyclic layers. The Rust execution engine then captures the selected sources and inputs through the physical workspace handle, schedules eligible dependency layers, and runs the same native C and C++ actions as `repo units exec`.

An interface edge keys on the header closure. An executable's `both` edge keys on the interface and implementation closures. The shared content-addressed store retains normalized header artifacts for dependent compiles, and restores successful library and binary results on subsequent runs. `--only` keeps its dependency closure. `--concurrency`, `--receipts`, `--json`, and `--file` use the existing command and receipt contracts.

## Verification

The Rust and TypeScript engine tests carry the same model and six neutral cases as the public harness. The initial run builds both units. A repeat hits both receipts. A private implementation edit reruns the library and executable with one unchanged-interface cutoff. A public header edit reruns both without that cutoff. Repeats after each edit hit both receipts and issue zero compiler calls. Both engines rebuild a library with a rejected cached artifact and replay its valid dependent. The Rust fixture also rejects a graph with a missing dependency and verifies the JSON file against the returned result. The synthetic Rust fixture passed in 0.49 seconds. The TypeScript suite passed three tests with 29 assertions.

On integrated frontend `a92c4a827fa1602888acfcb3c702eef902223e302cd80396d14fb202a739a3e3`, a real public interruption during the CMake plan child settled with exit 130 in 130 ms. The command emitted no stdout and published no receipt. The Rust CLI compiled without incremental Cargo output, and pinned TypeScript accepted the public measurement harness.

The public runs used the real CMake/Ninja provider and registered Apple Clang and archive processes on macOS, with a normal 2,048 MB host-capacity grant for each suite. The retained frontend was `a0cf831f8af54fc5fdd43250059c0b0168a68abf26f685802ea8eb1041f48aed`. An unselected third target was present in the CMake project. Both implementations admitted, built, and reported only the selected executable and its library dependency. All six report documents matched after excluding measured durations. Their keys, output digests, interface cutoffs, and latest receipt closure rows matched exactly.

| Case | Retained wall time | Rust wall time | Ran | Hits | Cutoffs |
|---|---:|---:|---:|---:|---:|
| Cold receipts | 6.636 s | 9.619 s | 2 | 0 | 0 |
| Initial repeat | 6.422 s | 11.081 s | 0 | 2 | 0 |
| Private implementation edit | 7.840 s | 11.893 s | 2 | 0 | 1 |
| Repeat after implementation edit | 10.733 s | 5.726 s | 0 | 2 | 0 |
| Public header edit | 10.663 s | 9.640 s | 2 | 0 | 0 |
| Repeat after header edit | 6.027 s | 9.137 s | 0 | 2 | 0 |

These are elapsed public command times after host admission. The two suites partially overlapped. A warm run skips compiler execution, but still invokes the current admitted CMake planner. The planner subprocess accounted for about 10 seconds in the slow warm profile, including runtime and tool store access. The six cases show no DAG speedup. The standalone action timings are recorded in [Native C and C++ Unit Action](native-cpp-action.md). This proof covers macOS with Apple Clang.

The first paired run found one shared-store difference. The retained scheduler recorded the output and header digests but dropped the library's header artifact. It now writes that artifact and validates the shared C++ schema and workspace-relative paths before replay or dependency staging. Both writers use the same content-addressed store and receipt keys.

The public shared-store replay ran under the normal 2,048 MB grant after about 26 minutes in the capacity queue. The retained frontend replayed both Rust receipts in 10.376 s. It compiled the same two units into a fresh store in 5.608 s. Rust replayed both retained receipts in 6.112 s. A final retained run repaired a library receipt with a rejected header path and replayed the dependent in 6.004 s. Both cache-only runs skipped the compiler action. Both keys and canonical receipt contents, including the header artifact and output closures, matched in all four cases after excluding stored durations.
