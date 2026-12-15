# 💻️ Client, Model, Dashboard, GraphQL, Hooks: Removal of the Important Document

Scope: repo modules except `🎫️tickets/` and `📚️library/`. Open, reopen and close no longer create, check or delete `📌️important/📝️.md`; the `🗑️generated` purge at close is kept.

## Changed
- `💻️client/⌨️cli/`: `📍️ticket-lookup` (removed `GetImportantFilePath`, preimage/creation structs, inspect/restore/remove/ensure/rollback helpers), `🏁️ticket-finish-reopen`, `🚀️ticket-open-create`, `📖️ticket-store`, `🎟️ticket-model`.
- `📐️model/🎫️work-aggregates/🦀️.rs`, `📐️model/📦️packages/🐹️go/🎫️ticket/🐹️.go`: field removed.
- `🎛️dashboard/`: journey driver asserts the ticket folder holds only `🎫️ticket.json`; fixture, schema (`importantPath` removed) and feature step updated.
- `🔗️graphql/`: recording context (Go + Rust) field removed; scope tests use the document path.
- `🪝️hooks/🧪️tests/🎫️track/🐹️.go`: fixture no longer creates the important file.

## Tests
- Removed `💻️client/⌨️cli/🧪️tests/⭐️ticket-important/`.
- Added `💻️client/⌨️cli/🧪️tests/🗑️ticket-lifecycle-and-generated-purge/🐹️.go`: purge, status tests, create/close/reopen leave only `🎫️ticket.json`, close keeps author documents, failed save restores the ticket.

## Results
- GraphQL scope Rust tests: 28 passed.
- CLI client Go tests not runnable (Go rejects emoji import paths for every test folder); hooks/GraphQL Go test files have no reachable `go.mod`.
- Project targets failed on infrastructure only (capacity record format 9 vs 10, refused Cargo.lock refresh, `capabilities-differ`, memory queueing).
- Dashboard journeys blocked by stray `🎛️dashboard/🧪️tests/🧭️journeys/📦️packages/🦀️rust/Cargo.lock`; `cargo check` of the journey driver fails only in concurrently edited `🏋️load/🦀️.rs`.

## Ticket Data
- `remove-empty-important-documents.sh` removed 792 empty `📌️important/📝️.md` bundles and empty legacy `📌️important.md` files from ticket folders. 7 non-empty `📌️important` folders and 52 non-empty legacy `📌️important.md` files remain as ordinary ticket content.

## Remaining References
- `AGENTS.md:2511` `ticketImportantPath : Ticket ⇀ 𝕊` (agents may not edit `AGENTS.md`).
- Paths to past tickets' important notes used as historical evidence (library tests, comments in `🧰️framework/`, `✏️s/`, `🌎️hub/`).
