# Panel tree presence ownership

Removed the tree-level selected/highlighted ID storage and setters: they collected bounded lists that `PanelTreeBuilder::build` discarded. Migrated glTF, Energy, FEM 2D and 3D, CAD, Sequence, Trinity and Imperative. glTF no longer passes or copies its selection to the tree builder; FEM panel render signatures likewise no longer receive unused interaction snapshots. The actual interaction-domain presence publication remains in `stamp_and_cache_interaction_ui`. Energy's explicit per-row selection and hover marker, CAD's explicit selected-row handling, and unrelated `TreeItemBuilder.selected` calls remain.

The portable regression compiles the production presence key lookup with a table-pick stub, checks visible rows against 1,025 selected IDs and independently compares four cases with SQLite. It also checks the tree setter removal and Energy's row mark. It passed; 19 modified Rust sources parse. This is not a full native integration test. The exact native repo test remained queued while the host reported 15 running grants and 16 waiters; it was cancelled without a result rather than blocking the handoff. Full native compilation and integration remain unverified.

## Files

- [🌳️tree/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs)
- [🧵️instance-root/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs)
- [🌲️panels/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🌲️panels/🦀️.rs)
- [👁️viewer/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🦀️.rs)
- [✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs)
- [🗿️artifact/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs)
- [🗿️artifact/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs)
- [🎛️play-app-editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs)
- [🔬️scoped-identity/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🔬️scoped-identity/🦀️.rs)
- [🗿️artifact/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs)
- [🖥️play-app/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs)
- [🗿️artifact/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs)
- [🛍️catalogue/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️catalogue/🦀️.rs)
- [📚️catalogue/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🦀️.rs)
- [🛍️catalogue/🦀️.rs](../../../../../../../✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️catalogue/🦀️.rs)
- [Portable regression](panel-presence-check.py)
- [Presence cases](panel-presence.json)
