# Development speed: findings and proposals (29.11. 12:25)

## Measured in this session
- At 12:21: 4 rustc on 12 cores; grants reserve 17.3 GB, the processes observed use about 5.7 GB. Swap 8.4 of 8.9 GB used.
- Five ticket-private build lanes (2D, 3D, 5D, hub, guest) each compile 800-1000 of the same crates. Our runners set RUSTC_WRAPPER="" and so never use the repo's content-addressed unit cache (.cache/b/r/m/u, 685 MB).
- Peak memory is the final link, not rustc: host-admission rustc 1.3 GB, link 82 of 94 s, 297 MB binary, whole closure as link input. Cancelled at 4.7-6.3 GB (ceiling 4096): puzzle 2D v1, 2D unit-tests, hub, 5D host-admission.
- The project-graph worker asks 6339 MB for one target, even with --exclude-dependencies, and once held 7 GB for 105 min.
- Builds lost to half-saved or incompatible edits of a shared tree: guest deps (docx), hub try 6, wasm (twice), hub m1 (twice).
- Verification cost: laws run only after a 1-2 h build, so wrong fixes surface late (cold release: committed, found by 2D days later).

## Proposals, by expected gain
1. Run every native build, agents' included, through the shared unit cache. Find out why tickets bypass it (locks, wrapper, lane sharing) and remove the need for private lanes.
2. Cheap test links: link artifact tests against a prebuilt dynamic library of the framework/plugin closure (debug profile only), so a test crate links only itself. Carving test files alone does not shrink the link: each new crate carries the same closure (l5d6).
3. Reserve memory per phase: small for dependencies, large only for the final link; let links queue one at a time. Today one reservation covers the peak of the whole run.
4. Atomic multi-file saves: agents prepare an edit set, a check compiles the touched crates, then the set replicates as one. Alternatively build from a fixed snapshot (needs a permitted, repo-owned mechanism).
5. Incremental, bounded project graph: read one owner's slice for one target; hard memory cap that is respected.
6. Run narrow law suites of a root crate (value, actor, job) automatically on each change to it, before dependents rebuild.
7. Thinner roots: value/actor/plugin crates sit under nearly everything, so a one-line change rebuilds about 1000 crates. Split stable contracts from implementations.
8. Assertion protection in tooling: report any loosened assertion or limit in a diff, so a weakened law is visible at once.
9. Route heavy units to larger fleet machines; 15.8 GB is below what these links need in parallel.

Items 1-3 are repo-owned work; none has been started. Numbers are from this machine only.

## Measured later (15:21): hashed symbol names
72% of object bytes were mangled names (mean 541 characters). `-C symbol-mangling-version=hashed -Z unstable-options` in our runners: largest rlib 305.6 -> 116.1 MB, 5D closure 13.85 -> 5.46 GB, 1255 crates from scratch in about 34 minutes. Link peak under this flag: not yet measured. Repo-wide use (`.cargo/config.toml`, all targets) would rebuild every machine once; backtraces show hashes instead of names.
