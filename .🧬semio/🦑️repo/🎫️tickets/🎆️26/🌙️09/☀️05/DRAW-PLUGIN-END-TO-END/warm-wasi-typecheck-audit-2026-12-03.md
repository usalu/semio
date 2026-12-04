# Warm WASI Type-check Audit

The registered product path is `SEMIO_BUILD_MODE=prototype repo ./📜️script.ts components iterate draw --snapshot-sources`. It captures the actual source generation and retains normal resource admission, provenance and publication. A historical successful run is `.cache/b/r/m/components/runs/wgIOb0l/r/units.json`, with 878 units and the old `p89e291/t-ce555540` lane. That lane is now absent, so its outputs cannot be reused directly.

A separate currently present lane `.cache/b/r/m/u/l/pba42b3/wasm32-wasip2/prototype/build` retains dep-info, rmeta, rlib, key and dependency metadata for `semio-os-vcs-entity-identity/1d7f1093001088bc` and `semio-plugin-time-travel-turns/335bd6fd4aff7494`. Its corresponding Draw component output directory is empty. Existence and matching historical unit names are not a current-input cache receipt; the managed ingress must select and validate actual units. Do not write to or directly compile against a managed lane.

The supported narrow diagnostic candidates, using ordinary shared-store admission, are:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-os-vcs-entity-identity --lib --target wasm32-wasip2 --locked --offline
repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-plugin-time-travel-turns --lib --target wasm32-wasip2 --locked --offline
```

These check the changed owners, not the complete Draw component or browser behavior. The historical successful WASI run measured those individual rustc units at 165,167,104 and 364,773,376 bytes RSS, respectively. Their current dependency rebuild cost, Cargo process overhead, actual cache hits and admission reservation are not established. The full historical Draw closure contained a 1,623,541,992-byte WASI unit, above 1.5 GiB. Consequently neither these historical peaks nor retained files prove that a new whole-closure check fits under 1.5 GiB. No build was started by this audit.
