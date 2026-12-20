# Repo CLI Missing Package Paths

The Layout prototype snapshot could not resolve the CLI's `semio-framework-repo-cli-build-request` path. Its crate name occurred only in the CLI manifest. The actual build-request admission source is mounted directly in `repo-cli/🦀️.rs`, and its guard and healing callers remain active. The nonexistent unused dependency was removed without changing that source or its callers.

The same direct-path scan found two additional nonexistent and unused dependency packages, `semio-framework-repo-cli-mesh-ensure` and `semio-framework-repo-cli-cache-status-command`. Their real source modules are also mounted directly in repo-cli. Their redundant dependency entries were removed. All remaining direct path dependencies in the CLI manifest now resolve to Cargo manifests. None of the three deleted crate names appeared in any repository lockfile.

`repo limits --strict` on the CLI manifest still reports 15 separate root Cargo.lock closure findings: eight missing CLI edges, six missing package rows, and a missing capacity-ledger edge in fleet-status-reader-context. These concern existing packages and were not regenerated while the component build holds capacity. No Cargo build or broad lock regeneration was started.
