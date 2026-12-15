# 🎫️ Tickets Module: Removal of the Important Document Mechanism

Scope: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/`.

## Outcome
- Open and reopen create nothing besides `🎫️ticket.json` (plus attached draft files); close neither inspects nor deletes anything.
- The transaction journal (`TransactionJournal`, `JournalStep`, `TicketOutcome.journal`) is removed: without the important steps it only logged trivially successful `save`/`rename` steps, and nothing in the repo product read it.
- `CreateExclusive` / `create_exclusive` is removed from the Go and Rust stores; only the mechanism used it.
- Walks no longer skip `📌️important`, draft attachment no longer reserves it, and the 256-character identity check now measures the document path.

## Files
Removed:
- `📦️packages/🐹️go/💾️important/🐹️.go`
- `🧪️tests/💾️important-document-transaction/` (`🥒️.feature`, `🐹️.go`, `🦀️.rs`)
- `🧪️tests/🧫️fixtures/💾️important-document-transaction/💾️cases.json`

Changed:
- Go (`📦️packages/🐹️go/`): `🏛️core`, `🛎️service`, `🔒️service-close`, `🆕️create`, `🔓️finish-reopen`, `🗂️files-plan`, `🗄️store`.
- Rust: `🦀️.rs`, `💾️documents/🦀️.rs`, `🔓️lifecycle`, `🪪️ids`, `📝️drafts`, `📄️codec`, `🐙️issue-sync`, `📇️index`, `🗄️store`, `📦️packages/🦀️rust/Cargo.toml`.
- Schema and docs: `🧬️schema/🔣️.json`, `🔮️oracles/🔣️.json`, `README.md`.
- Tests: `🔓️open-close-reopen-lifecycle` and `🪪️ticket-id-scheme` (feature, Go, Rust), `🔬️unit/🐹️.go`, `🔬️unit/🦀️.rs`, `📁️scope/🐹️.go`; fixtures `🔓️lifecycle.json` and `child-tickets.json`.

## Outside the Scope (Not Edited)
- `📚️library/🔣️schema-catalog.json` still lists the four removed schema types (handed to the library pass).
- `📚️library/🔍️discovery/🏷️package-source-classification/🧫️fixtures/🔣️.json` embeds an old tickets Go source with `CreateExclusive`.
- `AGENTS.md:2511` still lists `ticketImportantPath : Ticket ⇀ 𝕊` (agents may not edit `AGENTS.md`).

## Test Results
- Rust `cargo test -p semio-framework-repo-tickets --lib`: 28 passed, 0 failed.
- Go `@semio-tech/repo-tickets-go:test`: not run; project graph read hung twice, and `repo test-file` cannot route the Go test files (no `go.mod` above `🧪️tests`). Edits checked by hand only.
- Feature cases: crash in the harness (`Native storage root identity changed`); the untouched `🎫️ticket-document-codec` feature crashes the same way.
