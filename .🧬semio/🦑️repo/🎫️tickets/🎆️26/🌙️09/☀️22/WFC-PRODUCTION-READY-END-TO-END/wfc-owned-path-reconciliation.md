# WFC production path reconciliation

Read-only scoped Git status records differences from the index, not edit authorship. Shared worktree: these are review candidates, not an asserted complete ownership list. Reconcile each with the named ticket evidence and active agents before final attribution. Generated outputs and unrelated paths are excluded.

## WFC and Hub scoped candidates

The scope is the five WFC artifact owners and WFC Hub composition, including split dispatch crates, manifests, locks, tests, and component descriptor. Exact modified/untracked files at this snapshot:

```text
 M ✏️s/🔌️plugins/🀄️wfc/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧬️completion/🔣️.json
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️dispatch-envelope/🔣️.json
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🧪️tests/📤️publication/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🧪️tests/📖️contract/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📌️pin-solution/🧪️tests/🧫️preview/🔣️.json
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧪️brush-tool/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/retained.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧳️retained.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs
 M ✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🔣️.json
 M ✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🧬️schema.json
 M ✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-output-actions/🔣️.json
 M 🌎️hub/🧩️compositions/🀄️wfc/📦️packages/🦀️rust/Cargo.toml
 M 🌎️hub/🧩️compositions/🀄️wfc/🦀️.rs
 M 🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json
 M 🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🛂️.descriptor.semio
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/partial-preview.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️completion-wire/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🦀️.rs
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🏁️set-solve/🧬️schema/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧬️schema/🧬️mutations/🦀️.rs
?? ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/status.json
?? ✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-preview-json/🔣️.json
?? ✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-preview-json/🧬️schema.json
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/✏️editor/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/✏️editor/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/👁️viewer/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/👁️viewer/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/◻️2d/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/✏️editor/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/✏️editor/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/👁️viewer/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/👁️viewer/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🔲️grid2d/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/✏️editor/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/✏️editor/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/👁️viewer/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/👁️viewer/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🖼️bitmap/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/✏️editor/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/✏️editor/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/👁️viewer/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/👁️viewer/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧊️3d/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/✏️editor/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/✏️editor/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/👁️viewer/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/👁️viewer/🦀️.rs
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/📦️packages/🦀️rust/Cargo.toml
?? 🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/🧱️grid3d/🦀️.rs
```

## Shared framework candidate paths

These match receiving, tool payload, Bitmap store, WGPU detached effects/source boundary, capacity gate, and browser-closure topics recorded in this ticket. Some changes under a shared file may belong to other concurrent work; verify hunks against `wgpu-detached-effects.md`, `wfc-capacity-lane-loan-fix.md`, `bitmap-post-custody-liveness-audit.md`, `wfc-archive-createtile-receiving-audit.md`, and agent notes before attribution.

```text
 M 🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream/🦀️.rs
 M 🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream/🧪️tests/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/notice.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎟️lane-loan/🟦️.ts
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎟️lane-loan/🦀️.rs
 M 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🦀️.rs
 M 🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/🌳️intrinsic/🦀️.rs
 M 🧰️framework/🔨️modules/🚪️io/🔤️base64/🟦️.ts
 M 🧰️framework/🔨️modules/🚪️io/🔤️base64/🧪️tests/🔬️unit/encode-cursor.test.ts
 M 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧬️supersession/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/🟦️.ts
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript/📋️project.json
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧩️session-and-topology/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs
 D 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🧾️panel-records/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🧭️pumps/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧾️panel-records/🦀️.rs
 M 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/🦀️.rs
 M 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🦀️.rs
 M 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json
```

This is not exhaustive of React shell, store, or build fixes; use the notes and agent-owned file lists for additional exact paths rather than treating this snapshot as complete.

## Publication checks

The WFC Hub component JSON and `.descriptor.semio` are tracked and modified. Check them against the final authenticated component receipt and publish only from that matching final build; their modified state alone does not establish freshness. The tracked WGPU TypeScript package project schema is modified. WGPU stock frame-worker and boot artifacts must be checked using their canonical generator and receipt before smoke; do not assume generated cache files are tracked publication obligations. Runtime source publication and final component generation remain dependent on current build completion. `wgpu-detached-effects.md` also records that owner-keyed spawned history projection remains a distinct unresolved general issue, and native WGPU and end-to-end smoke were unverified at that note's time.
