# Grid2D rule tile selectors

The live tree had already acquired the `ChangeRule` endpoint fields, one sparse atomic patch, duplicate/unknown-tile refusal, inverse restoring both endpoints, editor routing, and a neutral mutation fixture. The remaining user-facing endpoint arguments were plain text. The grid action definition now declares both endpoint inputs as optional single staged `ArgSchema::Reference` fields using `wfc-grid2d-tile`. The existing staged form submits the chosen fields, direction and permission together to the same `ChangeRule`; the mutation semantics, deletion/recreation behavior and directed orientation were not changed.

The Grid2D `ArtifactEditor::document_query` now answers the established `semio.argument-options` capability from the current snapshot with tile IDs and labels, byte-limited pages, progress and an admission callback. Unknown kinds answer an empty list; too-small output and denied work fail closed. No synthetic persisted state is introduced. The fixture `✏️editor/🧫️fixtures/rule-tile-picker.json` and its JSON schema cover selection and name fallback, cursor and unknown kind. Rust tests were added for the action reference schema and query, and for a one-operation endpoint swap where changing one endpoint first would collide; the latter also checks inverse restoration. The existing change-rule fixture already covers unknown tile, duplicate pair and inverse. Solver previews remain fenced by the canonical document revision, as for other rule changes (`preview/🦀️.rs:64`); the new UI path emits the same artifact mutation.

Lightweight verification: normalized WASI and Darwin cfg(test) source closure `20261227T044902029Z-41901-s5mxb0` reported 28 records, zero unresolved inputs. AJV validated the neutral fixture and SQLite independently checked its three query results and unique-directed-pair atomic swap/inverse (`20261227T045015065Z-52348-bq7xlx`). These checks do not execute or typecheck the Rust implementation. The new and existing Rust tests, actual staged form interaction and revision behavior still need a native test/build after the active canonical compiler releases capacity. No Cargo build was started here. The earlier Reactor/replica check used quoted cfg values; its normalized rerun `20261227T045055392Z-59388-cmzifz` reported eight records and zero failures.

## Staged form integration and touched paths

`grid2d-rule-form.test.tsx` mounts the real `WindowActionPane` and staged reference controls with a mocked document-options boundary and shell scope. Run `20261227T045736930Z-25271-onv3g0` passed: the initial required-endpoints version opened, showed only returned options, staged both choices without dispatch, and emitted one action. Subsequently the product changed to optional endpoints and explicit keep defaults; run `20261227T050434490Z-67662-4mt67l` passed both two-endpoint and one-endpoint paths, each with a single dispatch and keep tokens, using a mocked options query. The harness does not call an actual WFC present-values query; unknown option rejection by the Rust mutation is covered by authored Rust tests, not executed here. The exact live Rust query and browser-to-component integration remain unverified.

Repository-relative paths touched for the selector work:

- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧫️fixtures/rule-tile-picker.json` and `rule-tile-picker.schema.json` in that folder
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔀️change-rule/🧪️tests/🔀️forbids/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🗺️manifest.ts`, recovered for the integration test byte-for-byte from g1-m10 and g1-m16 after matching the caller (SHA-256 `5b57353bfff7bd7f364e1a70858a14513e0bf989ba8845e20e53fc4ceedf9b88`).

Ticket-local inputs: `grid2d-picker-oracle.ts`, `grid2d-picker-source.json`, `normalized-source-check.ts`, `grid2d-rule-form.test.tsx`, and `grid2d-rule-form.vitest.config.ts`.
