# Quiz feedback contract parity audit

Read-only source inspection on 29 December 2026; no build or browser run was started.

## Proven mismatch

Forms JSON Schema `🧬️schema/📝️definition/🔣️.json:2097` and :2110 declare each field as a string with `maxLength: 512`. JSON Schema counts Unicode code points. Rust `🧬️schema/📝️definition/🦀️.rs:235,239` and TypeScript `🧬️schema/📝️definition/🟦️.ts:115,118` instead enforce a 512-byte UTF-8 limit. Thus 257 copies of U+00E9 are 257 code points but 514 UTF-8 bytes: schema accepts while both runtime validators reject. The change-block-field JSON schema repeats the same maxLength. A compact language-neutral boundary vector is `quiz-feedback-utf8-boundary.json`; it defines the text using a code point and repeat count to avoid a long opaque literal. A cross-implementation test should validate the same score against the published schema and both runtime validators after the contract chooses a common rule. This is a source-level finding, not a claim that a third-party schema validator was executed here.

## Other mappings inspected

The playbook score derives serde, Value, DSL record and canonical JSON with camelCase and optional fields. Forms TS JSON parser and projector explicitly preserve both keys. GraphQL exposes two nullable strings and Protobuf uses optional string fields 3 and 4; declarations were inspected, not independently encoded or decoded. Native binary pack records, projection and reconstruction all carry both optional strings. SQLite Rust and TypeScript projections and reconstructions use columns 36 and 37; the tests include empty string and Unicode. These are source traces, not a full interoperability proof.

Editor patching in Rust and TypeScript both clear ordinary whitespace-only feedback and retain nonblank text, whereas direct schema and storage accept empty strings. This may be intentional distinction between editor normalization and stored representation. Unicode whitespace semantics should be checked independently before claiming full parity.

## Browser fixture

The scored quiz journey at `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts:641` injects the strings into a fresh quiz backup before `forms.restore`, waits for the import dialog to close, enables show-answers, enters answers, submits and uses auto-retrying text assertions. It exercises correct, incorrect and hidden opposite feedback in both locales. It neither edits feedback through controls nor verifies a save/reload after editing. The historical 98-pass run predates this WIP change and cannot establish this modified journey passes; no timing instability was established by static inspection. The driver writes and checks the value before submitting, with default settle delay zero.

## Schema versus semantic admission

The existing neutral scoring fixture already contains `feedback.bounds`, consumed by Rust and TypeScript tests; the TS test uses `Buffer.byteLength` as an independent byte-count oracle. The Forms picture schema has `maxLength: 16384` and runtime byte admission, but picture source is constrained to an ASCII data URL, so this precedent does not demonstrate a multibyte policy. A scoped search of the framework schema module and Forms schema found no established UTF-8 byte-limit JSON Schema keyword. The discrepancy above is an observable difference, not necessarily a defect: `maxLength` may intentionally provide a necessary shape bound and semantic validation may impose the tighter byte budget. Documenting that layered contract and testing both results with the existing neutral bounds fixture avoids inventing a keyword.
