# Graph construction memory

The resident graph log recorded 24,341,300 live objects, including 12,069,551 strings and 2,832,726 arrays. The earlier capture found over two million typed witness rows. One owner, `@semio-tech/framework-rs`, accounted for 97,839 retained observations in that run. Two distinct retention paths were reproduced inside the graph construction owner.

## Changes and measurements

The fresh graph pass now interns typed witness tuples as they are built. Tuple keys preserve the kind, exact path, and fact type and value. Tables are scoped to one graph. Weak references prevent evicted rows from becoming permanently retained. The load path still drops its temporary table as soon as the stored graph has been read. Witness order and canonical bytes remained unchanged.

Owner admission now releases the fulfilled discovery payload as soon as it is consumed. In-flight work still coalesces, and an early failure is returned if its owner is demanded. The closure stores the target membership and generated dependencies it still needs after merging a result, reducing how long full parsed project and file facts stay reachable. Owner memo custody and paged fact reads still belong to their existing owner.

| Fixture | Measure | Before | After |
|---|---|---:|---:|
| 6,500 nodes, 1,950,000 typed row references, 40,000 paths | Added retained heap and external memory | 126,766,452 B | 66,139,080 B |
| Same typed witness graph | Peak RSS | 516,554,752 B | 355,794,944 B |
| Same typed witness graph | Elapsed | 4,022 ms | 3,133 ms |
| 700 owners, 3,500 file paths per owner, 18 targets with 500 input paths each | Added retained heap and external memory | 75,626,004 B | 6,237,578 B |
| Same owner closure | Peak RSS | 235,126,784 B | 192,561,152 B |
| Same owner closure | Elapsed | 8,621 ms | 5,486 ms |

Both fixtures call the actual graph owner functions with authored data. The typed witness fixture retained the canonical SHA-256 `9e4002bee35a0fe2482fb8b69701c14c671eb0b676f27e965334a7e5cec0cbda`. Owner admission retained SHA-256 `e80221b46f292e3f71f5c945dae387583881f5df756698466730ce4cf71c72af`. The two isolated fixtures measure individual construction phases. Their reductions cannot be added to estimate the full worker peak.

Run the [witness benchmark](measure-witness-memory.ts) with `repo tools exec --light bun -- <benchmark> before` and `after` from the workspace. The [owner closure benchmark](measure-owner-closure-memory.ts) has no mode switch and was run against the original and updated admission code.

Graph admission, closure and witness suites passed 75 tests with 5,965 assertions, including independent SQLite and serialized JSON comparisons. The existing layered witness storage test also exercises retained heap after reopening the graph.

## Full-checkout admission

The public Rust frontend invoked `run @semio-tech/repo-library-build-graph-rs:test --tool=semio --dry-run --service=off --lang=en --workers=off` against the real checkout. An OS sandbox denied writes into the checkout. The normal host gate, sealed Rust toolchain, and physical directory-partition machine state remained in use. The initial isolated service reached a genuine 2,692 MB graph grant (2,622 MB minimum, 2,048 MB host floor), then failed to allocate its slice spool because the scratch owner hardcoded a checkout path.

The scratch owner now resolves its declared `.cache/scratch` area through the same machine-state policy as the cache collector. Default checkouts retain their usual path. A private checkout within its declared state directory keeps its private cache. Scratch, GC and owner-facts paging suites passed 23 tests with 144 assertions, with Python checking the relocated directory and removal.

The fresh public retry received a 3,152 MB graph grant and allocated both slice and owner-facts spools on the isolated physical volume. The worker ran for 230.7 seconds and returned 159 admitted owners, 779 verified inventory and fleet records, and 791 expanded input closures. A path changed while it was reading the checkout. The normal freshness check discarded the affected owner, reused the other 158, and sealed the repaired graph. The public CLI logged `graph: plan answered and verified` and removed both scratch spools. The host then queued the separate 2,304 MB run request under the normal capacity policy.

Two-second `ps` samples recorded 2,088.38 MiB peak RSS for the slice process and 2,882.92 MiB peak summed RSS for the slice and its discovery workers. Shared pages may contribute to more than one process's RSS. Python independently hashed the 20,235,916-byte sealed plan artifact as `805ab307c91d0c19410a50ea368b8430f2f14ea12aa9ad7369214b25d6e744b6`, matching its content address.

The post-admission backend rejected the harness's unsupported `--service=off` option after 536.53 seconds overall. The corrected invocation is `run @semio-tech/repo-library-build-graph-rs:test --tool=semio --dry-run --lang=en --workers=off`. It inherits service configuration from the authored `SEMIO_SERVICE_LAUNCHD=off` setting.

The corrected invocation obtained a 4,135 MB grant after 208 seconds of graph wait, read and verified all 159 owners in 65.04 seconds, and resealed the slice. It reused 157 owners, inferred two, and passed the normal freshness check without a repair round. The slice process peaked at 2,175.17 MiB sampled RSS. Python independently confirmed the sealed plan's content hash `94dbbf0105415f3cc8f5126e72d7b2f80c486937966b6f5a75814611845ab3a8`. The later task-dependency install refused a read-only symlink across the isolated store boundary and returned exit code 1 after 385.42 seconds.

The dependency adoption owner only admits verified donors in the same store. A fresh install publishes `node_modules` source bindings, which would require edits to the live checkout for an isolated state. Semio task planning now uses the authenticated graph and issued phase without opening or installing task dependencies. Its source implementation still passes the normal source capture. Rust target expansion and the graph artifact pin keep their existing ownership. The scheduler, dependency preparation and backend share one parser for the plan request. The invocation and operation tests passed 22 cases with 490 assertions, including a yargs comparison for repeated, overridden and forwarded options.

The public retry exited zero in 145.81 seconds with canonical 718-byte dry-run output. Its trace recorded verified handoff, plan-only dependency admission, Rust graph preparation and graph pinning. That first successful command used the TypeScript planner because the full graph exceeded the native worker's 4 MiB ceiling.

The planner request now carries the graph fields the Rust planner reads. It keeps both orders, project and target identities, dependency edges and selectors, configuration validation facts, argument restrictions and affected-input facts when a file-based affected selection needs them. A 20,236,016-byte sealed plan produced a 525,907-byte native worker request. The [independent Python check](check-admitted-dry-run.py) verified the sealed artifact's content address and compared the native output byte for byte with the earlier public TypeScript output. Both produced SHA-256 `874f0581667826fbe8f3c2b728ecad85760d2ecd63a3eea1320ec3076941e272`. The real actor and neutral planner suite passed five tests with 87 assertions, including a graph with unused output data larger than the transport ceiling.

The final public run obtained a 4,804 MB graph grant, verified the graph handoff, selected plan-only dependency admission, and pinned the graph. The trace recorded `build:semio:native-dry-run`. The process exited zero after 575.62 seconds with the same 718 bytes as the public TypeScript plan. The separate run-capacity queue accounted for roughly 490 seconds. It left both scratch spools empty.
