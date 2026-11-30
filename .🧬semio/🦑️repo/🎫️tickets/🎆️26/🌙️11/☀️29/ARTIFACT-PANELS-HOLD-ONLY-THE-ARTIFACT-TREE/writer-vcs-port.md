# Writer and VCS on the current retirement API

Both plugins still used a retired framework API (old rot, unrelated to the panels) and did not compile.

- **Writer**: all ten library crates compile. The framework test crate `semio-framework-test-transient-preparation-law` is ported (settled close through `AuthoringWallet::run_settled`, owned factory retirement) and compiles. The editor unit tests still named constants that had moved to other crates; see `summary.md` for their state.
- **VCS**: ported; the history verbs (undo, redo, checkout) stay owned by the framework and are not declared by the plugin. Library check state: see `summary.md`.
