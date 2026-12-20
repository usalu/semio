# Retirement Input Audit

The former public re-export marker was superseded when decoder retirement loans moved into `semio-framework-value-native-decoding-loan`. The loan crate privately imports `NativePreparedDecodeControl`, exposes it in the prepared-work contract, and directly declares its owner crate. Live Rust references do not use the former public re-export path.

All four examined lockfiles include retirement ownership from both decoder and loan. The framework workspace additionally locks the job-context and job-receiving edges because those packages are workspace members and declare them as dev-dependencies. Cargo metadata confirms these dependency kinds. The other workspaces use the job packages as transitive dependencies, so their dev-dependency edges are omitted. The retirement package itself retains its physical-control dependency in all four locks.

The native Process input audit was updated to check this current ownership. Its retirement checks pass. The matrix and checkout-snapshot checks were updated to their current owners while retaining the portable-dependency requirement. The complete live audit passes. `repo limits` for the four workspace manifests reported two unrelated root lock mismatches in replica verb crates. The managed records check was queued for capacity when observed, and the coordinator subsequently cancelled it.
