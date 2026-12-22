# 🩹 First Errors of `semio-framework-repo-graph-producer` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T05:23:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cli-graph-reset -p semio-framework-repo-graph-producer -p semio-framework-repo-graph-tree-epoch -p semio-framework-repo-graph-pinned-snapshot -p semio-framework-repo-graph-generation-reader -p semio-framework-repo-graph-custody -p semio-framework-repo-graph-registry -p semio-framework-repo-library-build-graph -p semio-framework-repo-build-query-catalogues -p semio-framework-repo-cas-status -p semio-framework-repo-cas-reclaim -p semio-framework-repo-scheduler-command -p semio-framework-repo-scheduler-ticket -p semio-framework-repo-scheduler-tests -p semio-framework-repo-stage-lock -p semio-framework-repo-land-status-command -p semio-framework-repo-land-status -p semio-framework-repo-land-stage-command -p semio-framework-repo-cli-fleet-command -p semio-framework-repo-fleet-worker-report -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-fleet-contract -p semio-framework-repo-fleet-status-reader-fleet -p semio-framework-repo-fleet-status-reader-build-state`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:275)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:275:17
    |
275 |     let built = super::seal::build(&prepared.sealing, 2).unwrap();
    |                 ^^^^^^^^^^^^^^^^^^---------------------- argument #3 of type `&dyn Fn() -> bool + Sync` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/📦️packages/🦀️rust/../../seal.rs:100:8
    |
100 | pub fn build(sealing: &Sealing, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Built, Error> {
    |        ^^^^^                                    -------------------------------------
help: provide the argument
    |
275 |     let built = super::seal::build(&prepared.sealing, 2, /* &dyn Fn() -> bool + Sync */).unwrap();
    |                                                        ++++++++++++++++++++++++++++++++
```
