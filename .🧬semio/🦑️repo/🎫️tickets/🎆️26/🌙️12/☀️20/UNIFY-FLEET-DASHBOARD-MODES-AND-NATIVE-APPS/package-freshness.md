# Codebase Package Freshness

The Codebase snapshot publishes the newest observed change across a package's local source trees, recent replica edits, and known transitive dependencies. Four background workers scan each distinct package root with an entry limit and a time limit. Roots needed by packages with recorded builds are scanned first. Each result becomes available as it arrives, and the snapshot reports how many packages have had all their roots examined. A refresh uses the previous readings until replacements arrive.

A successful local project build supplies its recorded start and finish. A Cargo timing report supplies completion evidence for a compiled, identified workspace crate and a start time from its embedded timestamp or dated filename. A package is current when the scan has observed its known inputs since the build and every observed change predates the build start. It is stale when an observed change follows build completion. Missing evidence, partial scans, and changes that may overlap a build produce an unknown state.

The language-neutral fixture covers nine evidence combinations. Ajv evaluated all nine against independent comparison rules and compiled the response schema. Repository Rust tests also cover dependency cycles and timestamp parsing.
