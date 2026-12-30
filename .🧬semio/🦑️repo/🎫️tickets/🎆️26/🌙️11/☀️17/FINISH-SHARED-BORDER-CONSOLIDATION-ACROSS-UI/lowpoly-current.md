# Lowpoly ownership, history and native verification

Lowpoly now resolves paint gestures from the app-wide selected tool. Window-local utilities take precedence, an explicitly cleared tool stays cleared, and no selected paint tool opens a gesture. The duplicate stored paint selection and its mutations were removed from config, presence and all schema projections. The five paint gestures use retained command dispatch; app commands and window actions use their respective mounted routes. The model window also declares its localized pointer-cancel input.

The transform crate now declares its engine dependency. The glTF resource predicate used by the independent serde oracle is public, with eight portable literal-path cases. Drag cancellation restores the pre-drag value and clears the transient drag; cancelling an absent drag does nothing. Shared test support now uses the registered-operation settlement lifecycle and retains its cross-target helpers while removing compiler-confirmed unused imports.

The portable job fixture matches 68 declared publication routes, including paint-layer Artifact + Config and the file-import Artifact lanes. Lowpoly history input schemas now provide supported widgets, localized labels and typed references. Two self-contained editor fixtures cover a rename and a deletion whose inverse conflicts if the deletion is withdrawn.

Native verification: the transform Cargo check passed, the 16-case editor ownership test passed, and all seven operation tests passed. The full serial paint target had 19 passing cases, including all paint behaviors and command/action routing; its two history acceptance checks subsequently passed individually: the mounted history-input reader passes with the final vertex label, and the rename edit passes preview, withdraw, restore and reload. The delete case passes a non-vacuous conflict check on the cached native binary: two mutations, one blocked inverse, resolution, restoration, finalization and reload. The mounted eraser/fill/eyedropper sequence passed. The mounted typed-panel test selected a document without an active paint layer; its fixture now covers the initial document and selects a real active layer, with the parent running the rebuild. The mounted export and persistence cases remain with the parent.

Independent verification: Ajv validated the 30 mutation schema documents, both history payloads and the config/presence schemas; SQLite checked 16 ownership cases, 68 publication routes, the three drag-cancellation cases and the history before/after and conflict cases. Python pathlib checked eight glTF literal paths. GraphQL, protobuf and TypeScript schema checks passed, and 24 Lowpoly Rust files parsed. The queued duplicate history build was stopped before acquiring the target lock after the mounted input check passed.

## Files

- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs)
- [🖌️paint/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/🦀️.rs)
- [🦀️rust/Cargo.toml](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/📦️packages/🦀️rust/Cargo.toml)
- [🧵️retained-commands/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🔬️unit/🦀️.rs)
- [🧫️fixtures/uv-before-fill.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🧫️fixtures/uv-before-fill.json)
- [🪜️staged/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🪜️staged/🦀️.rs)
- [👯️multiuser/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/👯️multiuser/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/🧪️tests/🔬️unit/🦀️.rs)
- [🦀️rust/Cargo.toml](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/📦️packages/🦀️rust/Cargo.toml)
- [🕹️play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs)
- [🌐️model/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs)
- [🧰️kit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs)
- [🖌️paint-params-brush/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛠️options/🖌️paint-params-brush/🦀️.rs)
- [🧽️paint-params-eraser/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛠️options/🧽️paint-params-eraser/🦀️.rs)
- [💠️lowpoly/Cargo.lock](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock)
- [🔗️uri/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🔗️uri/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/🔬️unit/🦀️.rs)
- [🔗️external-resources/🔣️.json](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧪️tests/🧫️fixtures/🔗️external-resources/🔣️.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-dependencies.json](lowpoly-dependencies.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-dependencies.py](lowpoly-dependencies.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-metadata.py](lowpoly-metadata.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-scope.py](lowpoly-scope.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-native.py](lowpoly-native.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-syntax.cjs](lowpoly-syntax.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-tool-state.json](lowpoly-tool-state.json)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-tool-state.cjs](lowpoly-tool-state.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/lowpoly-schema-types.cjs](lowpoly-schema-types.cjs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/gltf-literal.py](gltf-literal.py)
- [🧬️schema/🔣️.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🔣️.json)
- [🧬️schema/🛰️.proto](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🛰️.proto)
- [🧬️schema/🔗️.graphql](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🔗️.graphql)
- [🧬️schema/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🦀️.rs)
- [🧬️schema/🟦️.ts](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🟦️.ts)
- [🎚️config/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs)
- [🧬️schema/🔣️.json](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🔣️.json)
- [🧬️schema/🛰️.proto](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🛰️.proto)
- [🧬️schema/🔗️.graphql](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🔗️.graphql)
- [🧬️schema/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🦀️.rs)
- [🧬️schema/🟦️.ts](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🟦️.ts)
- [👥️presence/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🦀️.rs)
- [📬️store-preparation/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🦀️.rs)
- [✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs)
- [🧰️support/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️support/🦀️.rs)
- [🔌️mounted/🦀️.rs](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/🦀️.rs)

- [Operation implementation](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🎛️operation/🦀️.rs)
- [Operation unit tests](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🎛️operation/🧪️tests/🔬️unit/🦀️.rs)
- [Operation fixtures](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🎛️operation/🧪️tests/🧫️fixtures/🔣️.json)

- [Paint command dispatch](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧬️dispatch/🦀️.rs)

- [Editor manifest](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs)
- [Interactive job fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🧪️tests/🧫️fixtures/🧪️interactive-job/🔣️.json)

- [Paint terminal fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/🧪️tests/🧫️fixtures/terminal.json)

- [apply-paint-stroke input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖌️apply-paint-stroke/🧬️schema/🔣️.json)
- [change-group-members input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧺️change-group-members/🧬️schema/🔣️.json)
- [change-paint-layer-blend-mode input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-paint-layer-blend-mode/🧬️schema/🔣️.json)
- [change-paint-layer-opacity input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌫️change-paint-layer-opacity/🧬️schema/🔣️.json)
- [change-paint-layer-visible input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/👁️change-paint-layer-visible/🧬️schema/🔣️.json)
- [create-group input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗂️create-group/🧬️schema/🔣️.json)
- [create-mesh input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕸️create-mesh/🧬️schema/🔣️.json)
- [create-object input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌱️create-object/🧬️schema/🔣️.json)
- [delete-group input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-group/🧬️schema/🔣️.json)
- [duplicate-paint-layer input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/👯️duplicate-paint-layer/🧬️schema/🔣️.json)
- [edit-paint-layer input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎨️edit-paint-layer/🧬️schema/🔣️.json)
- [move-selection input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚚️move-selection/🧬️schema/🔣️.json)
- [remove-paint-layer input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➖️remove-paint-layer/🧬️schema/🔣️.json)
- [rename-group input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️rename-group/🧬️schema/🔣️.json)
- [rename-paint-layer input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔖️rename-paint-layer/🧬️schema/🔣️.json)
- [reorder-paint-layer input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️reorder-paint-layer/🧬️schema/🔣️.json)
- [rotate-selection input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌀️rotate-selection/🧬️schema/🔣️.json)
- [scale-selection input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔍️scale-selection/🧬️schema/🔣️.json)
- [set-vertex-positions input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📍️set-vertex-positions/🧬️schema/🔣️.json)
- [splice-mesh input schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/✂️splice-mesh/🧬️schema/🔣️.json)
- [History rename fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🕰️history-rename/🔣️.mutation.json)

- [History delete conflict fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🕰️history-delete/🔣️.mutation.json)

- [Mounted panel tests](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/panels.rs)
