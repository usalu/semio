# Narrow BIM release compile

The supported local Cargo build route can compile the current Hub BIM component without asking the repository task graph to build the full site:

```sh
CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected repo cargo build --configuration=release --target=wasm32-wasip2 --packages=semio-hub-bim-component '🌎️hub'
```

The route expands to the shared-store locked Cargo build against 🌎️hub/Cargo.toml, selected package, wasm target and JSON artifact report. The chosen package is the authored BIM Hub cdylib; its plugin export mounts semio_hub_bim and that crate depends on the BIM editor, schema and viewer. The BIM catalog selects this crate for the s.bim.model editor. The component stage also explicitly selects feature unification and --lib; the narrow route does not add --lib, though this component declares a library target. This is a compilation diagnostic on the current live source, not a byte-identity claim for an immutable canonical release. No build was started.

The artifact report is not the shipped component receipt or a staged browser site. The release component receipt additionally binds profile, plugin/package identity, WASM digest and size, semantic descriptor digest, toolchain identity, source-tree digest and Cargo provenance Merkle root. Distribution expects a release-profile receipt and materialized module/bridge files; the BIM site declaration also selects static local storage and its own Vite release configuration. Use the existing full owned release/describe/publication workflow and its source cut to obtain those proofs; do not treat a narrow build artifact as deployable. Capacity, lockfile, toolchain, selected feature environment and current concurrent source changes can affect this diagnostic.
