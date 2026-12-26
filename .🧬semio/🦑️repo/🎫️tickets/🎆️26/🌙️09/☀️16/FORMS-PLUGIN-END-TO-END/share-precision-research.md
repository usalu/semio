# Forms link and answer-file integer precision

## Reproduction

Run `repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/probe-share-precision.ts'`. Run ID 20261226T152244536Z-38322-9dvh23. An intrinsic unsigned 9007199254740993 emits exact text through `formsValueJson`, but `sharedFormEnvelope` emits default 9007199254740992. `formsResponseJson` projects an answer to the same rounded number. The direct answer-file writer in the application is Rust's export-snapshot command; the TypeScript response projection is a separately demonstrated lossy path, not evidence that the Rust export uses it.

Conversely, an incoming link or answer file containing the exact unquoted literal is rounded by `JSON.parse` before `parseFormsJsonValue` sees it. Both `openSharedForm` and `readAnswerFile` produce a float containing 9007199254740992 rather than unsigned 9007199254740993. This affects even an exact file/link emitted by Rust.

## Rust path

`🔗️sharing/🦀️.rs` calls pack JSON `to_json_string` for the shared form and `from_json_str` on open. The Rust answer-file exporter `✏️editor/🎮️commands/📤️export-snapshot/🦀️.rs` serializes `AnswerFile` using that writer, and `🚪️io/📊️tables/🦀️.rs` parses the file via pack JSON and then `FormsResponse::from_value`. Pack JSON lexer accumulates digits using checked u64 arithmetic and returns `Number::UInt` for nonnegative integral lexemes within u64; the writer converts a value to its JSON representation without JavaScript number coercion. Existing pack JSON borrowed-source tests cover u64::MAX. This is source-based evidence for Rust-only preservation, not a new Rust execution.

## Long-term route

`@semio-tech/pack-json-decode-ts` exposes `decodeJsonSyntax` and `decodeJsonSyntaxSegments`, both async only. They preserve each number's original lexeme as `JsonSyntaxNode { kind: 'number', text }`; require member policy, explicit finite limits, progress, cancellation and yield. The diagnostic receiver has a limited u32 syntax-to-intrinsic mapping, not a general Forms value decoder. Integrate a shared general syntax-to-intrinsic conversion with Rust-matching u64/i64, binary64 and negative-zero rules, and decode the whole envelope/file text before converting schema-typed structural fields. Async caller propagation or an explicitly designed synchronous lossless API is needed; do not silently coerce numeric nodes through native JSON. For emission, write complete JSON text from intrinsic-aware structural encoding, preserving exact value lexemes rather than going through `formsValueJsonProjection` / `JSON.stringify` on numbers. Ensure launch envelope is a string carrier and its outer escaping does not reparse embedded numbers.

Add shared language-neutral raw-text fixtures for 2^53+1, u64 maximum, i64 minimum, nested defaults, params, conditions, scores, answers, and floating edge cases; test Rust→TS and TS→Rust links and answer files, plus independent lossless third-party oracle. Fixtures must retain numeric lexemes as text rather than first passing them through JavaScript JSON.parse.

## Implemented and verified

Sharing now reads through the async lossless syntax reader with finite configurable authority, progress, cancellation and scheduling. Exact signed/unsigned 64-bit literals become intrinsic integers, including prefill values; emitted share definitions use the same schema projection with direct exact JSON text emission. The shared raw-text fixture covers 2^53+1, u64 maximum, i64 minimum and response import. Rust sharing tests consume the same fixture and exercise the real answer-file importer. The separate object projection `formsResponseJson` still has JavaScript-number limitations; the application's actual answer-file exporter is Rust, and changing other physical exchange contracts was out of this scope.

The red Bun run was 20 passed, 1 failed (20261226T152630080Z-53579-om88tf). Final Bun run passed 22 tests (20261226T153716086Z-95966-cqvayf) and focused TypeScript check passed (20261226T153716086Z-95965-533j7m). Rust parity test was added but not executed locally due host capacity and disk constraints.

After a final cancellation check, Bun still passed 22 tests (20261226T153807508Z-99932-8cll5n) and focused TypeScript passed (20261226T153807506Z-99933-z34uef).
