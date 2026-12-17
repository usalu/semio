# Canonical owner wide-copy quote

The retained Hub build failed with E0599 because the one-item sealer called `widened_demand` through `ArtifactStoreCanonicalOwner`, whose trait and native implementation did not define it.

The canonical seal cursor now quotes copy credit for exactly the turns on which its existing wide-window algorithm chains. The native canonical owner exposes that quote through its object-safe contract; non-hash and narrow turns keep their existing demand, and capacity, release and depth demands remain unchanged. The caller still funds and owns the same original effect and its normal fallback.

The language-neutral copy-demand fixture passed its independent SQLite oracle. Rust fixture coverage checks all demand currencies; the existing wide-versus-narrow digest test is extended to fund precisely the quoted copy amount. The nightly Rust parser accepted both changed sources and the Rust test (`-Z parse-crate-root-only=yes`). No Cargo build or Rust test was run, so type checking and runtime behavior remain for the next retained build.
