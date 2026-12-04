# Renderer Rust test ownership

The `repo test-file --dry-run` selected `semio-os-kernel --lib` for both renderer paths. The workspace Cargo.toml lists `semio-renderer-wgpu-shell-tests-chrome-5` and `semio-renderer-wgpu-shell-tests-chrome-1`; their package manifests declare their respective `../../🦀️.rs` library roots. The chrome-5 root names `wgpu-navbar-footer-parity/🦀️.rs` in a `#[path]` test module; the chrome-1 root names `wgpu-ui-command-wiring/🦀️.rs`, which uses a literal `include!` for `window-close-gestures-and-generic-surfaces/🦀️.rs`. Both declarations use `#[cfg(all(test, not(target_arch = \"wasm32\")))]`. A bounded source scan found no other wgpu target directly naming either module.

The existing target index rejects every configuration other than exact `cfg(test)` and traverses only literal path modules, not includes. Correcting both requires extending the generic Rust owner graph while preserving conservative treatment of other configurations and avoiding false ownership from comments, strings, unsupported expressions, or ambiguous targets. The existing Rust source parser provides module/item boundaries and a `cfgImpliesTest` helper, but implication alone does not establish that the remaining target conditions hold.

An independent Cargo metadata request through `repo tools exec --light cargo -- metadata --offline --no-deps --format-version 1` remained at the host capacity gate and was stopped after 20 seconds without compilation. Package declarations and paths were inspected directly; they are not a substitute for a completed Cargo metadata oracle. At the time of this initial audit, no production changes had been made.

## Resolution and verification

The existing Cargo owner index now follows literal item-position `include!` edges through the Rust token and item parser, with bounded traversal and cycle protection. It proves `test` and the native exclusion of `target_arch = "wasm32"`; unsupported predicates remain unknown rather than being assumed true. Existing ambiguity refusal is preserved. The language-neutral `native-includes.json` corpus covers native and wasm conditions, unknown and negated unknown conditions, comments, strings, dynamic include expressions, cycles and ambiguous owners. The focused case failed before the change and passed afterward (12 assertions); the existing nested-module test also passed (4 assertions). Actual repo dry-run now selects chrome-5 for navbar and chrome-1 for the Interpreter leaf.

The broader Bun suite could not complete its Python-oracle cases because the supplied Python lacks `tomllib`; its final broad discovery case was canceled to conserve host capacity. Both the Cargo metadata oracle and a minimal pinned rustc witness through the repo capacity governor remained queued for memory, including with a 768 MB explicit reservation; neither compiled. Independent Cargo/Rust oracle verification remains outstanding.

## Owner-index review

The resolver previously stopped after an owner appeared in the first of its two bounded enclosing domains, which could miss an exact owner in the second. It now checks both and retains the existing ambiguity refusal. Unknown native conditions no longer erase explicit path or literal include edges: the index retains reached paths separately as uncertain, and selection refuses a matching uncertain candidate with a localized conditional-owner error. Proven false conditions and unrelated paths do not cause refusals. Traversal remains bounded and does not scan extra domains.

The language-neutral `cargo-uncertainty.json` regression failed before the change and passed afterward with seven assertions, covering enclosing-domain ambiguity, uncertain direct and transitive paths, a proven-false path, unrelated fallback, and an uncertain competing owner. The prior native include corpus still passes all 12 assertions. A fresh real dry-run still selects chrome-5 and chrome-1 for the two renderer files. The fleet attempts subsequently ended with no idle machine / queue timeout and did not run those tests locally.

## Typed ownership index

The resolver and owner index now return explicit `certain` and `uncertain` collections instead of encoding uncertainty into a NUL-prefixed path. The path keys remain literal, and the router merges both candidate lists before applying the existing ownership checks. The NUL delimiter remains only in the private traversal deduplication key. After updating the tests to the typed contract, the uncertainty case demonstrated the expected failure against the old interface and passed after the change; the uncertainty, native include, and nested-module cases passed 7, 12, and 4 assertions respectively.

## Independent native Rust compiler witness

The managed pinned Rust compiler linked the standalone witness after capacity admitted the request. The 1,029,968-byte test harness, SHA-256 `283254a201b0de963097b594c5267a0b5ab8a861c92df3eec9283e022bfd8d7f`, listed exactly `suite::fixture`. Running that test passed 1/1. This independently confirms Rust enables the native `cfg` module, follows the literal include and excludes the wasm-only missing module. The router corpus separately exercises uncertain cfg and multi-owner ambiguity.
