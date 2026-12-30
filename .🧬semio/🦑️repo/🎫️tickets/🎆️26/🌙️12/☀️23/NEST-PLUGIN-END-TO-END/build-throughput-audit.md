# Build retry throughput

The managed compiler assigns pooled lanes by workspace and crate affinity, with a shared unit-cache wrapper by default. Lane retention publishes provenance ledgers before release; it does not promise that compiled targets remain indefinitely, since idle lanes are evictable. Reuse depends on surviving storage, compatible source, toolchain and unit keys, and selection of a suitable lane. The exact qd700ac lane and a cache hit on the next retry are not guaranteed. The fresh-component retry policy explicitly allows Cargo to rebuild only affected inputs when source changes during its process.

The documented cargo --fresh-lane option deliberately creates an empty lane, although unit caches can still supply matching units. No supported manual warm-lane selection for browser-site was established. Retry the same authenticated root-script operation and let the managed compiler choose its lane and caches; do not copy targets or alter provenance. No build was started and no cache mutated in this audit.

## Held checkout WASI verification

The documented repo cargo build interface supports locked WASI builds for a workspace but exposes no retained checkout digest or held-cut selector. Internal snapshot Cargo contracts require issued authority and manifests inside the held cut. The browser-site component-source digest route is an authenticated native release reuse operation, not a separately established WASI check. No supported independent check against the currently held checkout was found; this review does not prove that no other command exists.
