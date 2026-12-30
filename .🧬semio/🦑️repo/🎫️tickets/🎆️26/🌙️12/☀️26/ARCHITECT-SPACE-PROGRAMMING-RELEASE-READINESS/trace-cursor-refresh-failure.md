# Typed-operation refresh failure

The failing candidate’s minified `bzn` is the trace cursor view-state helper. Shell refresh calls it with the shell root reference and live window IDs; the shipped helper had regressed to a one-argument global map and iterated the root reference, producing `t is not iterable`. The failure is in the host cursor consumer before guest view dispatch; it is not evidence of a frozen guest wire incompatibility.

Restored root-scoped cursor claims with exact latest-window ownership, stale publish/release refusal, document-retirement cleanup and per-document/window trace residency. Hook activation is deferred to effects, including StrictMode replay, avoiding a discarded render taking ownership. The live caller’s two-argument contract is retained.

The existing SQLite-backed neutral claim test passed (`20261228T195624710Z-65421-rea88a`). Five React/JSDOM tests passed (`20261228T195614036Z-64854-ecyj17`), including root isolation, delayed callbacks, replacement/retirement and strict effect replay. These are source-level checks; a new Play build and actual browser receipt are still required.
