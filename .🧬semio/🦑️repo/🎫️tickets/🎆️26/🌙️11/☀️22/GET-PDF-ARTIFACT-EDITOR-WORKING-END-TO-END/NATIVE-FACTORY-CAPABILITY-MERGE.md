# Native Factory Capability Merge

The shared projection retains the ordered non-app capability rows and requires them to match each member. The aggregate starts with the first member’s full capability sequence and appends structurally distinct app-scoped rows in member order. Full descriptor reconstruction and exact per-member descriptor bytes remain checked. The native manifest model normalizes omitted capabilities to an empty vector, and TypeScript now normalizes both forms as well. PDF factory descriptors explicitly contain arrays.

The Rust regression constructs PDF members with differing app capabilities, checks reconstructed semantics, and rejects foreign component, shared version and non-app scope changes. A native build was deferred to avoid competing with the active release route.

The pinned Bun/tree-sitter and source-contract checks passed 2 tests / 8 assertions in repo run `20261212T203827089Z-24291-eo11mm`. The test deliberately reads the live source relative to its ticket location: the repository snapshot in the prior two runs contained the pre-change module. This is syntax and structural evidence, not Rust compilation or execution.
