# Lowpoly empty paint stack

The Layers panel previously offered Add only inside the active-layer rows. An existing object with an empty stack or a stale active-layer index therefore had no way to add a layer from that panel. The existing Add row is now shared by the active-layer and empty-stack paths; it remains absent when there is no object. This adds no separate container or gap.

Layer rows now set their own selected state, making the active layer available to the shared renderers and accessibility semantics; the tree-level selection call was a no-op. A second portable fixture covers first, second, and stale active indices, and SQLite independently verified its expected booleans. Both the empty-stack and selected-row native regressions passed.

The language-neutral fixture covers no object, an empty stack, an existing active layer, and a stale active index. SQLite independently validated all four expected counts, and Tree-sitter parsed the changed panel and test sources. A source-level baseline reproduced the missing fallback before the change. The native panel regression was queued behind Puzzle on the shared Cargo target; that queue was cancelled to batch it with the subsequent UV changes. Native tests remain pending.

WGPU routes declared command IDs from normal UI action descriptors through `resolve_declared_command_address` and an addressed `CommandInvocation`, matching the React host promotion. Direct guest action rejection is not a normal-entry failure.

UV camera and fit now use a typed persisted-local window configuration owner. The retained reducer and synchronous handler emit addressed window mutations, and UV rendering reads the addressed window snapshot. The sibling-window fixture covers independent pan and fit, and SQLite independently checked the expected isolation. The [AJV fixture check](lowpoly-uv-schema.cjs) independently accepted the UV configuration schema and valid state while rejecting zero zoom and an out-of-range revision. Tree-sitter parsed 41 Lowpoly sources and the fixture route audit found no mismatches. The earlier camera-only editor and mounted test source type-checked without Rust errors, but the mounted test link was stopped by the host memory warden at 4,176 MB over its 4,096 MB final-link ceiling. The subsequent UV settings batch has not yet been compiled. The two-window regression was moved to a smaller focused target; both focused targets compiled and linked successfully. Checker, stretch, pixel snap, island selection, scale-axis behavior, and pending UV transforms now belong to that same pane owner; transform Apply resolves and clears its originating pane. Pack margin/rotation and seam angle remain app-wide authoring inputs. Native checks passed for independent camera/fit, checker, and slider state and for shared authoring options. The transform-reset fixture initially selected from the UV pane, which has no selection domain; it now selects from the model pane and its corrected native run is queued.

## Files

- [Layers panel](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️layers/🦀️.rs)
- [Panel tests](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️layers/🧪️tests/🔬️unit/🦀️.rs)
- [Empty-stack fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️layers/🧪️tests/🧫️fixtures/empty-stack.json)

## UV window ownership files

- [UV window configuration and owner](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🎚️config/🦀️.rs)
- [UV configuration schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🎚️config/🧬️schema/🔣️.json)
- [UV window scene](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs)
- [Editor integration](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs) and [retained command routing](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs)
- [Camera handlers](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎥️camera/🦀️.rs), [framing helpers](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🎥️framing/🦀️.rs), [crate entry](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs), and [Cargo manifest](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml)
- [Mounted sequences](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/sequences.rs) and [window fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/uv-window.json)

- [Layer selection fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️layers/🧪️tests/🧫️fixtures/layer-selection.json)

- [Focused UV ownership regression](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🪟️uv-window/🦀️.rs)

## Model camera scope

The model camera remains in shared config. Moving it requires updating the model scene and world-pointer gesture plane together. The UV pane also exposes Project from View/Camera, whose app command currently reads that same camera, but `ArtifactOwnedToolJobContext` captures only the initiating UV window config. An exact model-pane camera requires a typed request carrying the selected pane camera or a framework cross-window snapshot capture; the existing command input must remain until that authority is wired. Modal gestures have a separate retained lifecycle.

- [UV local settings](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🖼️uv-settings/🦀️.rs)
- [UV command handlers](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧵️uv/🦀️.rs)
- [UV utility fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🪟️uv-window/utility.json)
- [Model scene](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs) and [modal pointer handlers](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️operation/🦀️.rs)

The model-window schema, reusable owner macro, standalone model owner, and two-camera fixture are drafted but not yet mounted or tested through the app; the active UV build is being kept stable. AJV accepted both model-camera fixture states. ProjectUv must use the explicit-target read-only capture hook for its named model pane, without declaring a WindowConfig write lane.

- [Draft model camera schema](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🎚️config/🧬️schema/🔣️.json)
- [Draft model owner](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🎚️config/🦀️.rs), [shared owner macro](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window-config/🦀️.rs), and [two-camera fixture](../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🪟️model-window/fixture.json)
