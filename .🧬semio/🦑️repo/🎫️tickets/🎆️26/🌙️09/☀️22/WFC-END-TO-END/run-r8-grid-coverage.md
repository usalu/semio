# Grid Example Coverage

## Native test changes

- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🧩️outcome/🦀️.rs`: the existing terminal law now requires satisfiable results, unique and complete open-cell coverage, and independently enumerates every directed face adjacency of the actual returned assignment. It applies masks and each axis boundary independently, including x wrapping in pipes-3d. An independent rule predicate handles explicitly directed rules, their opposite-direction swapped pair, closed allow-list and deny precedence. A focused synthetic law checks inverse, unmentioned pair, deny ordering and boundary behavior. Grid3D snapshot has no rotational symmetry property; its applicable symmetry is the documented opposite-direction inverse.
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs`: terminal payload versus batch solver now covers pipes and terrain.
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧪️tests/🔬️unit/🦀️.rs`: terminal payload versus batch solver now covers blocks and pipes-3d, while retaining blocks-specific vertical assertions.

## Validation

`repo tools exec --light python -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/grid3d-edge-oracle.py` passed independently: 202 directed open faces for the masked blocks grid, 126 for the x-periodic pipes grid, and the closed/inverse/deny examples. The native law asserts those independent counts. This check validates the enumeration and rule examples, not any live Rust solver output.

No Cargo/native test was launched due to the concurrent memory-heavy sessions; compilation and execution of the changed Rust tests remain unverified. No production API or runtime dependency changed.
