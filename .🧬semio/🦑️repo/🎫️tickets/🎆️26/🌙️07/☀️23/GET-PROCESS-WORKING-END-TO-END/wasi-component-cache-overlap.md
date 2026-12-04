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

## V9 to V10 graph comparison

After normalizing only the exact held-root paths, V9 and V10 have the same unit counts. In both graphs the Store engine acquired the replay-census feature and twelve otherwise identical units point to its changed identity. Full dependency-graph hashing and a separate reverse dependency traversal agree that 670 of 1,043 Process units and 653 of 829 Robotic units have matching graph structure. These counts do not validate artifact reuse. A cache decision also needs the actual source bytes, toolchain, observed action keys and all recorded inputs. The V10 build remains the authoritative source-bound run.

## Text artifact runtime edge

The held V10 Process graph builds semio-s-artifact-stdio-txt-tests as a normal wasm32-wasip2 library unit with no features. Its direct parent is semio-s-artifact-stdio-txt, whose public root reexports runtime applications, codecs, contributions, engine and I/O from that library. Rustc spent several minutes on this unit in the observed compile. A source split can put runtime definitions under a runtime owner and keep tests in the test target. Measure the resulting compile and link inputs before claiming a performance gain. No removal or change was made during the held build.

## Extension-to-extension overlap on the sealed V10 source

The four extension graphs contain 827 units in common when compared by full unit metadata and recursively normalized dependency identities, including each edge’s flags. Wood shares 827 of 829 units with Robotic. Concrete shares 827 of 829 units with Robotic. Metal shares 827 of 829 units with Robotic. These graphs were captured against one sealed source, but actual cache reuse still depends on Cargo artifact keys and a valid shared intermediate store. The overlap explains why the remaining extensions can reuse most of the compile graph, subject to their own host reservations and links.
