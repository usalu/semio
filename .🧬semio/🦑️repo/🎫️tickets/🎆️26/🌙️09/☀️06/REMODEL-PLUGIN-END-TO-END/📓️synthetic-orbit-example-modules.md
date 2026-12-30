# Synthetic-orbit example test modules

Before the change `repo examples verify remodel` reported exactly three `taxonomy/dead-example-leaf` breaches: the `reopen`, `ready-tool`, and `release` Rust test leaves were textually included rather than reached by `#[path]`. The parent now declares these three canonical modules. Each leaf imports `super::*` to retain access to the parent fixture functions, constants, types and imports that the textual includes used; leaf test bodies are unchanged. Leaf-local helpers are not referenced by the parent or other leaves.

The focused verifier was rerun and reported `[examples.verify] ok (remodel)`. A source and ticket-script search found no exact fully qualified references to these test names; the one ticket script mentioning a name uses an unqualified filter, which continues to match. Fully qualified Rust test selectors now include `examples::synthetic_orbit::tests::reopen`, `::ready_tool`, or `::release` before their existing function names.

No native compilation or Rust test execution was run because the native compiler lane is reserved. The example verifier establishes reachability, not Rust type correctness or runtime behavior.
