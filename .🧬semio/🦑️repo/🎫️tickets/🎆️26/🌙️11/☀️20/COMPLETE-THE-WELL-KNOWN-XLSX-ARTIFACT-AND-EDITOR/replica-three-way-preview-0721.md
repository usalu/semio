# Scoped three-way preview

The verified 40 pairs were compared against this machine Git HEAD `2dab52f85178f2288e999a81f1422a5d11c2d98a` and the archived 03:49 local snapshot. HEAD is local evidence only; neither baseline is established as the common ancestor of the coordinator version. An event base hash is recorded independently per file in the [full manifest](🗑️generated/replica-merge-preview-0720.json). A match to that hash does not by itself establish the local ancestry.

Against local HEAD: 39 paths differ on both sides (12 clean text merges, 27 conflicts), one differs only locally (clean). Against the 03:49 local baseline: 39 differ only on the coordinator side and one differs on both sides; all 40 textual previews are clean. The latter is expected because the captured local side is unchanged since 03:49 on 39 files, and it is not evidence that these coordinator versions are safe to adopt.

[Clean preview archive](🗑️generated/replica-merge-preview-0720.tar.gz) SHA-256 `396c7822a665e7de4edb8bd696bbb0ba84494ebad4e5304d6bbc07ac3269a54e`; it contains only clean outputs, independently rehashed. Conflict exit codes 1–127 count textual conflicts; no conflict-marker output is included. Previews were not applied, compiled, or published.

The XLSX clipboard implementation and its unit test both conflict in the HEAD-based preview. The plugin runtime clipboard contract test also conflicts. These overlap active clipboard and parser integration; a clean textual result elsewhere is not a semantic or source-cut compatibility proof.

| Path | Local HEAD relation | HEAD merge | 03:49 relation | 03:49 merge |
| --- | --- | --- | --- | --- |
| `Cargo.lock` | both | clean | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs` | both | conflict | both | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/cancellation.rs` | both | clean | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧬️mutations/🧭️cell-address/viewport.json` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/↩️retained-inverse/replacement-equality.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` | both | conflict | only-peer | clean |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🧪️tests/🔬️model-laws/🦀️.rs` | only-local | clean | only-peer | clean |
| `🌎️hub/Cargo.lock` | both | conflict | only-peer | clean |
| `🧰️framework/Cargo.lock` | both | clean | only-peer | clean |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️fold/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/📎️member-owners-media-edge-and-clipboard/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️tool-run-member/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🧪️tests/🪟️retained-window-config/🦀️.rs` | both | clean | only-peer | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/🦀️.rs` | both | conflict | only-peer | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts` | both | conflict | only-peer | clean |
