# Process and Robotic WASI Build Overlap

The current Process and Robotic locked preflights both use coherent source cut `36c5d9e62ebe3`. Both build scripts use the same Cargo target and build directories. The two components have separate locked workspaces.

| Comparison | Robotic units matched in Process |
| --- | ---: |
| Package, target, profile, platform, mode and features | 822 of 826 |
| The same fields, with the full graph of labelled dependency edges | 95 of 826 |

The full-graph comparison normalizes each dependency's unit index to its target unit and retains every other edge field. Recursive dependency fingerprints and an independent six-round partition refinement both yielded 95 exact structural matches. Four Robotic units have different own fields, including its two component crates and host inputs `syn` and `bitflags`. Fourteen otherwise matching units directly resolve a different dependency contract.

| Host input | Process | Robotic |
| --- | --- | --- |
| `syn` | 2.0.119 | 2.0.117 |
| `bitflags` | 2.11.1 | 2.13.2 |

The changed host packages feed macro and parser units. Their downstream graph differences explain why top-level crate or unit counts make overlap appear much larger. These structural counts are diagnostics. Cargo's observed fresh or compiled work on the Robotic phase will supply actual cache reuse and timing. Some existing cache entries can come from older valid invocations.

Keep the current coherent candidate and its two locked builds. Parallel Robotic startup would compete with the same physical memory budget and the same Cargo build directory. After acceptance, pilot a coordinated locked-resolution policy for intentionally shared host inputs. Compare exact feature graphs and cache hits before and after the pilot, then require both component and browser law verdicts.
