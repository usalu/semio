# C121 Hub direct prerequisites

At this read-only sample the active owner log had 2,005 parseable compiler-artifact frames. The retained `semio-hub` manifest declares these immediate normal dependencies for `os-hub`. Observed matching package or target frames are shown below; absence means only that no matching artifact had appeared in this log at the sample.

| State | Immediate dependencies |
| --- | --- |
| Observed | semio-hub-artifact-authority, semio-hub-directory, semio-hub-directory-contract, tokio, futures, semio-framework-async, semio-framework-async-slots, semio-framework-trace, semio-os-kernel |
| Not observed | semio-hub-artifact-checkin, semio-hub-artifact-creation-service, semio-hub-auth, semio-hub-directory-service, semio-hub-inference-catalog, semio-hub-inference-committer, semio-hub-inference-ledger, semio-hub-inference-runtime, semio-hub-inference-runtime-contract, semio-hub-lag-rebootstrap, semio-hub-ledgers, semio-hub-local-bootstrap, semio-hub-native-openable, semio-hub-route-models, semio-hub-routes, semio-hub-runtime, semio-hub-state, semio-hub-trusted-catalog, semio-hub-trusted-catalog-contract, semio-hub-trusted-catalog-descriptor, axum, semio-hub-gis, semio-hub-inference-binding, semio-os-kernel-db |

For one missing direct dependency, `semio-hub-native-openable`, its immediate normal dependencies not yet observed are `semio-hub-trusted-catalog-descriptor`, `semio-hub-stdio-catalog`, `semio-hub-gis` and `semio-hub-vcs`. Its other two immediate dependencies, `semio-hub-artifact-authority` and `semio-framework`, have frames. This does not enumerate transitive work, prove a final link or yield a completion percentage. No Cargo, promotion or owner action was performed.
