# Duplicate root Cargo workspace members: root cause

## Findings
- No tool writer produces duplicates. The three repo writers are already idempotent:
  - `addWorkspaceMembers` (authoring/crate-tree/render): `new Set` plus byte sort.
  - `removeWorkspaceMembers`: filter only.
  - `publishMembership` (`repo ./script.ts members --write`): derives the array from the filesystem.
- The duplicates came from ad-hoc ticket scripts and hand edits. Agents add members with one-off `register-crate.py` / `carve-*.py` scripts (e.g. NORM and BIM tickets) that do a substring check or prepend a line, and with direct edits.
  - Two machines (or two agents) that each insert the same line at different positions of the replicated file, once merged, leave the entry twice.
  - A substring check can't see an entry written in a different form.
- The root array is not byte-sorted. The canonical writers would sort it, but ad-hoc inserts do not.
- The strict parser (`parseCargoWorkspaceContribution`) is unchanged and still rejects duplicates.
- Gap fixed: a duplicate made `members --write` crash in discovery before it could repair anything, so the one repair tool was unusable.

## Fix
`🗂️workspaces/🦀️cargo/🟦️.ts`:
- `cargoWorkspaceDuplicateEntriesV1(text)`: lists repeated `members`/`exclude` entries.
- `dedupeCargoWorkspaceEntriesV1(text)`: keeps the first occurrence and its order.
- `publishCargoWorkspaceMemberships` now pre-checks the root `Cargo.toml` before discovery.
  - `members --check` (project target `members-check`) fails fast with the duplicates listed.
  - `members --write` drops them atomically.

## Tests
- `🧪️tests/🧽️dedupe/🟦️.ts`, driven by the language-agnostic fixture `🧪️tests/🧫️fixtures/🧽️dedupe/🔣️.json`.
- Idempotence, third-party `@iarna/toml` cross-check, and the strict parser still throwing.
- A guard that the real root `Cargo.toml` has no duplicates.
- Run: `cd 🗂️workspaces/🦀️cargo && repo tools exec --light bun -- test ./🧪️tests/🧽️dedupe/🟦️.ts ./🧪️tests/🧩️contribution/🟦️.ts` (4 pass).

## Guidance for agents
Add members with `addWorkspaceMembers` (idempotent, sorted), or `members --write`, never by line insertion.

## Open
The `members-check` target caches on library inputs only, not on `Cargo.toml`, so the cached run can hide a new duplicate. Not changed.
