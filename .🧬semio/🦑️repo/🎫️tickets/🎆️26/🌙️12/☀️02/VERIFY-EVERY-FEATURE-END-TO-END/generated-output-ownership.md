# Generated output ownership

The live repository graph reported 4,147 tasks and 2,285 edges with zero errors, zero warnings, and zero blockers after the three producer declarations were corrected. The three prior `output-feeds-own-input` warnings came from real writer inputs. The paired consumers still receive the generated output through the graph.

- The Go source-policy writer excludes its generated runtime registry. Its Go test target still consumes the registry, and the writer still reads the observation, retirement, and cache policy inputs.
- The dependency baseline writer excludes its destination and is explicitly side-effecting. It derives records from the current dependency inventory and stamps them with the current time and HEAD. The freeze verification target still reads the baseline.
- The plugin child-group pin writer and checker now declare the Rust mount sources present in the pin inventory. The writer excludes its own inventory, and the checker reads it. The checker runs without caching because a transitively mounted path can fall outside the currently declared directories.

The [language-neutral contract fixture](generated-output-inputs.json) exercised all three actual manifests through the production graph laws and independent SQLite glob evaluation. Before the changes it found all three self-inputs and 31 omitted pinned paths on each child-group target. After the changes both graph and SQLite checks passed, including after the pin refresh.

The production child-group checker independently failed because its pin data was stale. The generator identified 21 changed source records. Two crates gained the existing store test-support dependency, verified against their Cargo manifests and the lock. Two law hashes changed, with one assertion moved between them. The generator produced 16 unique obligations and 425 assertions, both equal to the old totals. The [Python oracle](verify-child-group-pin-content.py) independently verified source byte counts and SHA-256 values, Cargo declarations and lock edges, and law totals.

The production writer refreshed the inventory, the production checker returned `child-group pins current`, and the same Python oracle passed against the actual written file. Its SHA-256 is `8bc080dafca6fd8c346818726e869972a6845c2e2d7b76aff4c67e441d4cd422`. This verifies the generator and its output. The Rust law bodies still require compilation and execution separately.
