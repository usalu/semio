# DWG window ownership and linked rendering

Drawing and modification modes are app tools. Selection, panning, zoom-window and the three measurements are window utilities. The app-wide tool remains selected while a utility takes precedence in its own window. The canvas has no initial utility, so a newly selected app tool can receive gestures in every unclaimed canvas. A typed drawing command sets the app tool and clears only the addressed window utility. A request to arm navigation or measurement updates that window alone.

Each command targets the addressed canvas transient. Commands from side panels resolve the focused canvas, falling back to the first attached canvas, and never read the panel's projected utility as though it belonged to that canvas. A recorded explicit null prevents that projected value from returning. A caller window absent from the app roster is never replaced with a sibling canvas. The command job emits a window transient mutation against the captured authority. Rendering each canvas reads its own transient. The session, camera, tool options and in-flight press therefore cannot be overwritten by a sibling's command.

Side panel renders declare the canvas whose session they need. The renderer asks the window transient registry to validate that the target belongs to the current app's window roster, has the declared kind and has a registered owner. The editor and viewer adapters forward the declaration. The body retains its own window-scoped transient, and the declared canvas transient is attached separately to its artifact view. Bodies without a declaration retain ordinary window-scoped capture. A missing, foreign, wrong-kind or unregistered target is refused rather than silently reading a different pane. DWG's layers, properties and drawing panels use the target declaration. Window command target selection and linked panel rendering share the same canvas resolver.

The repository fixtures cover nine window and utility combinations, eight render addresses including wrong-kind and unregistered-owner failures, the full tool and utility catalog, and three alternating gesture events. The Rust suite includes the actual editor and app target declarations, emitted effect ownership, manifest definitions, serialized canvas sessions, and a distinct body and linked canvas carried through ArtifactView. SQLite independently checked the nine window rows, eight render target rows and three gesture rows. A standalone Rust harness compiled the actual utility resolver and classification, then passed all nine window cases and all 37 catalog entries. A second harness compiled the actual render capture method and passed the eight render target cases. Tree-sitter parsed the changed DWG command, mode and test modules and the five changed non-trait framework Rust modules.

The native AC1024 suite passed all three window scope, catalog/effect ownership and alternating session tests after registering interaction definitions before builder validation and retiring the fixture utility maps. The expanded native AC1018 canvas-target and manifest test also passed. The tests-19 registry run exhausted two 20-attempt loops with exit 143 under resource pressure; its test crate emitted no source errors before termination, but the integrated test did not execute. The isolated Rust harness compiled the actual production capture method and passed all eight target cases, independently checked against SQLite.

Two independent Puzzle builds compiled the declaration view crate after its window-transient dependency was added. Offline resolution updated the root and DWG workspace lockfiles for the declaration view dependency. The framework workspace does not include that package.

## Files

- [Cargo.lock](../../../../../../../Cargo.lock)
- [🖊️dwg/Cargo.lock](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock)
- [✏️editor/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs)
- [🎮️commands/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs)
- [🧪️tests/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🦀️.rs)
- [🧪️tests/scope.json](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/scope.json)
- [🧪️tests/catalog.json](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/catalog.json)
- [🧪️tests/sessions.json](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/sessions.json)
- [🕹️interaction/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs)
- [✏️edit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs)
- [🪟️main/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [🔬️unit/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs)
- [🫧️transient/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🦀️.rs)
- [🪟️retained-window-input/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/🦀️.rs)
- [🪟️retained-window-input/render-target.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/render-target.json)
- [👁️view/Cargo.toml](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust/Cargo.toml)
- [👁️view/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🦀️.rs)
- [🔭️artifact-view/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs)
- [🎛️artifact-app-trait/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs)
- [✏️artifact-editor-trait/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs)
- [👁️artifact-viewer-trait/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs)
- [🖊️editor-app/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs)
- [📖️viewer-app/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs)
- [🖼️render-surface/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/dwg-scope-sqlite.py](dwg-scope-sqlite.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/dwg-isolated.py](dwg-isolated.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/dwg-render-isolated.py](dwg-render-isolated.py)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/dwg-registry-verification.md](dwg-registry-verification.md)
