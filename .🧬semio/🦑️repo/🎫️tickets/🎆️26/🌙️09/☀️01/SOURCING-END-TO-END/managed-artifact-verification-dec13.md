# Managed Artifact Verification Extraction

The managed Sourcing watcher now uses a shared ticket helper that performs its existing lease, activation receipt, captured-source, per-plugin prepared verdict and served-byte digest checks before and after the same boundaries. It returns an async verifier with the ingress hash. The optional retained source root is compared only inside the held-source callback. Readiness, keeper handshake and the watcher lifecycle are unchanged.

An isolated six-case test exercises the actual helper with controlled ports for valid state, lease swap, receipt swap, stale component, changed bytes and wrong retained root; it passed 1 test / 13 assertions against a SQLite oracle. The actual helper imports and the existing keeper handshake passes three tests. A wider unrelated required-boot test has one stale lexical assertion: current activation uses an equivalent `environmentOf(pluginId)` helper instead of the former inline expression; its other five checks passed. No browser, build or owner restart was launched.

The mock-based test now executes its six-case SQLite fixture in a child Bun process, preventing `mock.module` from replacing real imports in other suites. A combined run of managed verifier, managed journey, functional binding, roster, native evidence, keeper handshake and fallback-cut tests passed 16 tests / 64 assertions across seven files.
