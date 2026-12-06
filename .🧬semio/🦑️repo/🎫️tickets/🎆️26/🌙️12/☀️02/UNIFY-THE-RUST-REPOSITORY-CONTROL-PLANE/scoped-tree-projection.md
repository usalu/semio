# Scoped Repository and Goal Trees

The filesystem tree source now visits only the normalized selected subtree and builds file and folder records from a single traversal. A file scope emits only its exact considered file. Scope components match the physical directory entry spelling, including on case-insensitive filesystems. Ignore rules, symlink exclusion, folder inclusion, record ordering and selected-root identity remain covered by the existing inventory and the scoped tests. The default repository context projection filters the records it was given in their original order.

The public and dashboard standalone goal trees now read only goals and tickets using the same conversions as their corresponding monorepo trees.

## Public timing

Seven interleaved macOS subprocess pairs per command used one physical checkout with 10,800 source files in 180 unrelated sibling directories. The table shows wall time from process start through receipt of stdout. Both binaries were debug builds.

| Public command | Predecessor median | Candidate median | Speedup |
| --- | ---: | ---: | ---: |
| Scoped monorepo subtree | 478.99 ms | 9.74 ms | 49.2× |
| Scoped monorepo single file | 506.13 ms | 10.02 ms | 50.5× |
| Standalone goal tree | 490.13 ms | 8.15 ms | 60.1× |

## Qualification

The exact candidate `c5d5c05a9aad7a383b2e905077dd737728ba8523cb030e19e7527bcd993bcd94` passed 45 independent and paired checks against predecessor `f8feba135ca6334015c0e7045c407b5bd06617ac43a90704575ee4e6113319bc`. The neutral fixture uses Python's filesystem walk and pattern primitives for file and folder membership and checks physical goal and ticket documents against the goal hierarchy. Public JSON matched byte for byte for full, normalized, missing, case-mismatched, file, ignored and symlink scopes. English and German goal output matched in text, Markdown and JSON. The fixture isolates Git ancestry because the shared candidate also includes independent checkpoint routing changes.

The selected-root regression passed from both working directories with byte-identical exported events. Focused native tests passed 31 Codebase, 14 GraphQL and 6 dashboard domain cases, including exact recording order, path component boundaries and stopped inventory visits. The locked physical source envelope passed on macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. Wall times and public commands were exercised on macOS.

[Selected materials](scoped-tree-materials.txt) · [Neutral cases](scoped-tree-cases.json) · [Public comparison](verify-scoped-trees.py) · [Subject receipt](🗑️generated/routes/scoped-trees-subject.json) · [Timing receipt](🗑️generated/routes/scoped-trees-comparison.json)
