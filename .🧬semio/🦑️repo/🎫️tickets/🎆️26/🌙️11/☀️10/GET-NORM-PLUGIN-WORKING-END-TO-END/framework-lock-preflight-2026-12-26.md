# Framework Cargo lock preflight

At this read `🧰️framework/Cargo.toml` has 597 explicit members, all 597 member manifests exist, and each member package name occurs in the local-package rows of `🧰️framework/Cargo.lock`. The reported `semio-framework-capacity-estimates` and `semio-framework-replica-daemon` are explicitly in `[workspace].exclude`, not members, and are not reached in the path walk below; their absence alone is not evidence that the Framework lock is stale.

A bounded pure TOML walk from those members included normal, build and dev path dependencies of explicit members, normal and build path dependencies of other local packages, and all target/optional declarations without attempting Cargo feature resolution. It visited 736 package manifest paths with zero missing manifest files. Seven names were not present among source-less Framework lock rows:

- `semio-framework-blob-folder`
- `semio-os-services`
- `semio-os-store-sync`
- `semio-os-store-sync-folder`
- `semio-os-store-sync-native`
- `semio-os-store-sync-wasm`
- `semio-plugin-interpreter-fixtures`

Fifteen local dependency-name edges in present package rows were absent from the respective locked dependency lists:

- `semio-os-directory-client` → `semio-framework-actor`, `semio-os-services`
- `semio-os-kernel` → `semio-framework-actor`, `semio-os-services`, `semio-os-store-sync`, `semio-os-store-sync-native`, `semio-os-store-sync-wasm`
- `semio-os-pack` → `semio-framework-dsl`
- `semio-os-spr` → `semio-framework-async`
- `semio-os-store-one-item` → `semio-framework-job-context`, `semio-framework-job-testing-caller`, `semio-framework-trace`
- `semio-plugin-host-operation` → `semio-framework-job`
- `semio-plugin-interpreter-runtime` → `semio-plugin-interpreter-fixtures`
- `semio-plugin-original-actor-context` → `semio-framework-trace`

These are exact counts for the declared-path overapproximation, not a Cargo resolution verdict: the walk does not evaluate features, target conditions, version conflicts, registry entries or every possible dynamic dependency rule. No missing member or local manifest was found. Concurrent edits can invalidate this observation immediately.

After the active emitter settles, the supported narrow managed resolution-only command is:

```sh
repo cargo --store=shared --configuration=release -- update --offline --workspace --manifest-path '🧰️framework/Cargo.toml'
```

The repository's offline lock-only path selects no native owner preparation and avoids compiling; its Cargo ingress retains normal lock custody. `--workspace` narrows update selection and `--offline` prevents fetching, but neither proves the resulting diff is limited to these rows: inspect the lock change and resolved dependencies, and allow failure if cached resolution is incomplete. A lock change changes the retained source cut and requires recapturing/reissuing any exact-cut renderer, font or component evidence. Do not reconcile while the active emitter holds a cut or lock-sensitive preparation. No Cargo, graph, lock mutation or build was run for this audit.
