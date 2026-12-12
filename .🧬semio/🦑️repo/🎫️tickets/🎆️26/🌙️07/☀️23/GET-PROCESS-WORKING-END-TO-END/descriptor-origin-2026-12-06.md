# Descriptor Emitter Origin After Cache Relocation

The fresh source-cut dev launch passed overlay validation and published browser support. The descriptor prerequisite then tried to execute a compiler witness from the old checkout-local Cargo store. Its workspace and mode were still valid. The recorded Cargo home was `.cache/b/r/m/cargo/home` within the checkout, while the managed compiler's Cargo home was under the relocated machine state.

The old read entered the artifact task and threw. That failure closed Original resource admission, so catching it as an unusable publication left the replacement build unable to acquire its compiler resources. A standalone descriptor command also needs a real managed invocation. The graph-based attempt spent more than two minutes in graph planning and was cancelled before it compiled.

The retained packet inspection now compares both the workspace and the expected Cargo home before executable access. A valid packet from the old store returns a foreign origin verdict and releases its reader cleanly. The existing managed prerequisite can then build and publish a fresh emitter. Executable reads still require the complete matching witness.

The new regression reproduced the same-workspace, wrong-Cargo-home decision. All 20 prerequisite tests passed, including SQLite and the independent source-change oracle. The three-file managed typecheck passed with 2,711 used files confirmed unchanged. A live read of the actual installed descriptor packet returned the expected foreign-origin verdict against the relocated store. The normal managed dev route was restarted to exercise rebuild through its own invocation.
