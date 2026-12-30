# Drawing workspace duplicate members

Canonical Procedural release preparation refused the live `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml` workspace. Its authored `members` array listed each of `🍱️companion-4`, `🍛️companion-5`, `🍜️companion-6` and `🍲️companion-3` twice. Removed only the later duplicate line for each; the first occurrence and all other entries remain.

The diagnostic comes from `parseCargoWorkspaceContribution` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`, which checks duplicate patterns while admitting workspace membership; workspace discovery and member matching call that validator.

Python `tomllib` independently parsed all 55 remaining members, found 55 unique entries and confirmed that every member's Cargo.toml exists (run `20261227T085948889Z-55898-9oxzqh`). The repo's `runtimeParseTomlV1` plus `parseCargoWorkspaceContribution` accepted the same 55 members and 5 exclusion patterns (run `20261227T085948898Z-55899-tdgctz`). No native build or prepare was started. This check is scoped to the named workspace and does not attest every workspace in a future capture.
