# Block 3D visibility

The empty representation list currently means show all, yet the toggle mutation removes an id from that same empty list. Thus the first hide is a no-op, and hiding the last visible representation is indistinguishable from show all. Store excluded representation IDs instead; quick select computes exclusions against the current document.

The schema, Rust view/config mutations, world rendering, toggles, quick selector and TypeScript twins now use hidden IDs. The selector displays a localized custom state for partial selections. A four-step JSON fixture drives the Rust mutation and inverse test; a Lodash test independently computes the same states. Direct Lodash and AJV checks passed. The repository Rust test-file route exited 75 before running because live tool promotion cannot resolve the native renderer generation module; the Rust code remains unverified until the repository test route is restored.

Changed paths:
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌍️world/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️world/☑️options/🧱️representations/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️world/☑️options/🔀️quick-representation/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖼️set-window-representations/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🟦️.ts`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️world/🟦️.ts`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🔣️visibility.json`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️world/🧪️tests/🔬️unit/🦀️.rs`

The alternate `repo test-rust` route remained at tooling freshness admission and was cancelled to release the shared queue. The ticket remains open for Rust test and integration verification.

Selector follow-up: control IDs and values now use disjoint `all`, `custom`, and `representation:<id>` namespaces; the bridge decodes exact IDs including empty strings. The custom control maps to no mutation. `🔣️selector.json` covers empty, reserved, and prefix-like IDs, with Rust bridge tests. A `repo tools exec --light node` fixture check passed all five cases. Rust execution remains blocked by repository tooling. Additional files: `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️play-app/🦀️.rs`, `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🔣️selector.json`.

Mesh identity follow-up: the shared 3D model hashes full UTF-8 URLs with FNV-1a 64 and assigns sorted suffixes for true collisions. Editor and viewer deduplicate identical URL declarations and use the shared IDs in instances; meshless representations no longer emit dangling mesh references. The JSON fixture covers distinct equal basenames, a long data URL, a duplicate, and Unicode; a light Node oracle passes all five. Rust tests were added for model, editor visibility, and viewer references but were not run because repository test tooling is blocked. Changed: `🧬️schema/📸️snapshot/🦀️.rs`, `🧬️schema/📦️packages/🦀️rust/Cargo.toml`, `🧬️schema/🧪️tests/🔬️unit/🦀️.rs`, `🧬️schema/🧪️tests/🔬️unit/🔣️mesh-ids.json`, `✏️editor/🌍️world/🦀️.rs`, `✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️world/🧪️tests/🔬️unit/🦀️.rs`, `👁️viewer/🎭️modes/👁️view/🪟️windows/🌐️world/🦀️.rs`, and its unit tests, all under the 3D any subset.

The persistent independent Bun oracle `🧬️schema/🧪️tests/🔬️unit/🟦️.ts` passed 1 test and 12 assertions through `repo tools exec --light bun -- test`.

Static compile-contract pass checked 3D model exports, pointer/reference types, config and selector mutation call sites, fixture paths, declared test dependencies, and current editor/viewer render and localization signatures. No additional concrete mismatch was found; no compiler was launched. Rust compilation remains unverified.

Preview review: a retained hover is scoped per window but world rendering previously displayed it for every active utility. A utility change is host-owned, so rendering must gate the preview on the active surface brush. The transient is not cleared by this change; on returning to the brush, a fresh hover or leave event updates it.

Preview regression: `🌐️world/🦀️.rs` now includes the hover marker only for the surface-brush utility. The language-neutral `🔣️preview.json` drives a Rust rendered-scene test and an independent Lodash test in `🧪️tests/🔬️unit/🟦️.ts`; the latter passed 1 test and 5 assertions via `repo tools exec --light bun`. Rust compilation and the scene test were not run. The host owns utility switching, so retained transient state is not cleared on tool change; a fresh hover or leave updates it when brush is reactivated.
