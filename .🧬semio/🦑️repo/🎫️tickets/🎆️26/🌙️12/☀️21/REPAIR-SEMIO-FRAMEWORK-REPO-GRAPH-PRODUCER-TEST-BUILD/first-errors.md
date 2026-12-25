# 🩹 First Errors of `semio-framework-repo-graph-producer` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m17 at 2026-12-25T10:33:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-resident-drain -p semio-framework-repo-claim-command -p semio-framework-repo-build-reporting -p semio-framework-repo-bench-comparison -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-cli-leases-command -p semio-framework-repo-test-file-plan -p semio-framework-repo-test-file-contract -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-typecheck-planner -p semio-framework-repo-cli-graph-reset -p semio-framework-repo-graph-producer -p semio-framework-repo-graph-tree-epoch -p semio-framework-repo-graph-pinned-snapshot -p semio-framework-repo-graph-generation-reader -p semio-framework-repo-graph-custody -p semio-framework-repo-graph-registry -p semio-framework-repo-library-build-graph -p semio-framework-repo-build-query-catalogues -p semio-framework-repo-cas-status -p semio-framework-repo-cas-reclaim`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🧪️tests/🦀️.rs:275)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🧪️tests/🦀️.rs:275:17
    |
275 |     let built = super::seal::build(&prepared.sealing, 2).unwrap();
    |                 ^^^^^^^^^^^^^^^^^^---------------------- argument #3 of type `&dyn Fn() -> bool + Sync` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/seal.rs:100:8
    |
100 | pub fn build(sealing: &Sealing, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Built, Error> {
    |        ^^^^^                                    -------------------------------------
help: provide the argument
    |
275 |     let built = super::seal::build(&prepared.sealing, 2, /* &dyn Fn() -> bool + Sync */).unwrap();
    |                                                        ++++++++++++++++++++++++++++++++
```
