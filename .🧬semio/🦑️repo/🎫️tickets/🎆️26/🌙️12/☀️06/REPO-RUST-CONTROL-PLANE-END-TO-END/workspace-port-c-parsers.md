# Port C stream "parsers": `repo schema parsers report|apply|check`

## Native
Crate `semio-framework-repo-schema-parsers` (plus `semio-framework-repo-schema-json-text`) under
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🪞️parser-projection`.
All 10 TS files are ported (declared-types, documents, guard-helpers, json-text, leaf-writer, parser-files, parser-render, type-render, unowned, plus the 🟦️.ts orchestration as `🎯️projection/🦀️.rs`). "parsers" is in `NATIVE` of the router (`🧬️schema/🦀️.rs`).
Regexes run on `semio_framework_repo_discovery::js_regex`; offsets are UTF-8 bytes vs UTF-16 units in TS (only distances differ, never order).

## Vectors (cargo test -p semio-framework-repo-schema-parsers: 7 passed)
Language-agnostic JSON corpora recorded with the TS tests (each also checked in TS against Ajv, graphql, protobufjs, tree-sitter-rust, tsc) are now consumed by Rust tests in `🧪️tests/🦀️.rs`:
declared-types, rendered-forms (GraphQL/protobuf/TS text), nullable-fields, integer-widths, generic-types (full apply on a temp tree, refusal, no `as unknown as`, then `check` clean), guard-helper block prefixing.

## TS vs native on the real checkout (same instant, `workspace-port-c-parsers-ts-run.ts` vs test dump `PARSERS_DUMP_DIR`)
- `parsers check`: stdout byte-identical (9111 bytes), exit 1 on both (real drift present).
- `parsers report`: stdout byte-identical (146537 bytes), exit 0 on both.

## Gaps
- `apply` not diffed on a copy of the real checkout (too large); covered by the generic-types apply vectors only.
- Speed: measured only in the debug build (~15 min per command vs ~30 s for TS under bun); release build not measured. A hotspot (likely the js_regex scans / per-module re-parsing) should be profiled in release.
- Ajv/protobuf/tsc independent checks stay in the TS tests; Rust has no independent library for them.

## Changed files
- `.../🪞️parser-projection/🧪️tests/🦀️.rs` (new vector tests)
- Pre-existing from the killed agent, verified compiling and passing: all `🦀️.rs` in `🪞️parser-projection/*`, `📦️packages/🦀️rust/Cargo.toml`, `🔡️json-text/📦️packages/🦀️rust/Cargo.toml`, root `Cargo.toml` members, router `🧬️schema/🦀️.rs` + its Cargo.toml dependency.
- `workspace-port-c-parsers-ts-run.ts` (oracle runner), this report.
