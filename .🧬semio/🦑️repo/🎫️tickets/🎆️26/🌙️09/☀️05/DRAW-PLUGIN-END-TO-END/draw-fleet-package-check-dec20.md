# Fleet Draw Component Check, December 20

The fleet `cargo check` catalog exposes `configuration`, `--lib`, `--bins`, `--tests` and one checkout-relative operand; it does not expose `-p` or `--packages`. The worker’s native `check-route` accepts a relative path, adds `/Cargo.toml`, and expands to `cargo check --keep-going --lib --manifest-path <operand>/Cargo.toml` through the shared prototype Cargo ingress. It does not add `--workspace`. The Draw component directory below is a real package manifest named `semio-hub-draw-component` whose parent workspace is Hub, so ordinary Cargo selection for that manifest should select that package and its transitive dependencies rather than all Hub members. Fleet operand validation and actual remote execution of a package-manifest operand were not tested.

A possible **live-replica** bounded diagnostic, once specifically authorized, is:

```sh
SEMIO_FLEET_STORE_ROOT=/Volumes/semio-store repo fleet run --on=g1-m02 --seconds=1800 cargo check --configuration=prototype --lib '🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust'
```

This is a candidate syntax inferred from the registered operation and native expansion, not a successful run. It is a host-target check and its transitive dependency closure may be large; it is not a WASI link, a runtime test, a browser result, or validation of the held e340 cut. Do not silently substitute the Hub root operand: that selects a broader workspace.

At 19:31 UTC `repo fleet status --section=hosts --state=free` reported g1-m02 free, approximately 6.7 GB available and 21 GB free disk; the separate authenticated `why-not-ready g1-m02` said setup ready and registered with the scheduler. This is placement evidence only: the origin cut must be fresh, the worker must have the exact current replica, and its own sealed implementation must successfully promote. The earlier authenticated g1-m17 smoke was accepted then declined because its sealed implementation differed from its replica and could not be promoted; current checks reported g1-m17 readiness 75 minutes old and g1-m04 readiness 113 minutes old, despite fresh free host samples. No remote operation was dispatched in this audit.
