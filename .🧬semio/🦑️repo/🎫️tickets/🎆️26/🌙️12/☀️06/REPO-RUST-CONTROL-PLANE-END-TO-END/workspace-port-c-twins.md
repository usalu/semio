# Port C, stream twins: `repo schema twins generate|check|annotate` native

Crate `semio-framework-repo-schema-twins` (`📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🦀️.rs` plus the modules model, dialect, json, pattern, type-render, typescript, rust, protobuf, graphql, equivalence). The router (`🧬️schema/🦀️.rs`) lists `twins` in `NATIVE` and dispatches to `run`.

## Evidence
- `cargo test -p semio-framework-repo-schema-twins`: 7 tests pass. `every_recorded_case_replays_the_typescript_commands` replays the TS-recorded vectors (`🧪️tests/🧫️fixtures/🧬️twin-vectors/📼️cases.json`, schema `🔣️.json` beside it, recorded by `workspace-port-c-twins-oracle.ts` from the TS owner: shapes, refs, unions, leaf aggregates, protobuf/graphql, rust leaf and record structs, owned-elsewhere, style, args errors, `--out`, annotate), plus collation, JSON round-trip, record-prefix pattern and cancellation (exit 130) vectors, plus `the_real_checkout_has_no_drift_in_any_twin` (`check --strict` on the real checkout).
- Real checkout, old header: TS `check --strict` and native `check --strict` both print byte-identical `identical=8329 style=0 drift=0` (json 2645, typescript 2639, protobuf 206, graphql 206, rust 2633); native 18 s, TS 11 s (release runner, cold page cache).
- Header change: `generatedBy` in the two dialects (`✏️s/🔌️plugins/📕️norm/🧬️twin-dialect/🔣️.json`, `.../⚖️compliance/🧬️twin-dialect/🔣️.json`) is now `repo schema twins generate`; neither generator hard-codes the text (TS and Rust both read `typescript.generatedBy`), so no code change was needed. Native `check` then reported typescript style=2639 (header only), one native `generate` rewrote exactly those 2639 twins (written=2639), and native and TS `check --strict` afterwards both report identical=8329 style=0 drift=0.
- 7 din4108 mutation TS twins outside any enabled dialect, the freshness test doc, `wire-twins/drift/🟦️.ts` and `schema-sync/🐍️sync.py` carried the old text; replaced by sed (header text only).

## Gaps and notes
- The twins crate tests ran in a private target dir because the shared one was lock-blocked for two hours by other builds; the router crate was not rebuilt by me.
- `🧰️framework/🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🧫️fixtures/🔣️.json` still contains the old text as tokenizer fixture data (recorded input, not a header); left alone.
- The old text remains in this ticket folder's historical reports only.
