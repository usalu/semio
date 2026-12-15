# Rust Orphan Tests Audit

Script: `rust-orphan-audit.py` (read-only, Python 3.11+ for `tomllib`; run `python3.14 -I rust-orphan-audit.py <repo> <out>`). Raw JSON output lived under `🗑️generated/` and is deleted at ticket end; this file is the durable result.

## Method

- Workspaces: root `Cargo.toml` and `🧰️framework/Cargo.toml` (plus plugin workspaces). Membership = explicit `members` entry (explicit members override `exclude`) or transitive path dependency of a member inside the workspace root and not excluded.
- Reachability: from every member package's lib/bin/test/bench/example/build roots (declared `path` plus autodiscovered `tests/`, `src/bin`), following `mod x;`, `#[path=".."] mod`, and `include!`. A `.rs` file is an orphan candidate when it sits under a `🧪️tests` folder or contains `#[test]`/`#[cfg(test)]` and no compiled target reaches it. `include_str!`/`fixture_text!` readers are not followed, so candidates in `🧪️tests` folders without `#[test]` are often fixtures, not orphans.

## Totals

- Cargo manifests scanned: 6552 (6208 packages, 5487 listed or auto-member of some workspace).
- Packages containing tests but in no workspace: 6 (all in tickets scratch, plus one excluded embedded package), see below.
- Orphan Rust test-file candidates: 1513 (framework 125 with tests and 231 without, plugins `✏️s` 626, tickets 531, `🏅️standards`/oracles/guest 615).
- Packages with tests that are members of a workspace other than the root (plugin and hub packages run in their own workspaces by design; for `🧰️framework` members whether `repo test-rust` accepts them is unverified beyond `semio-framework-job-return`, which passed the membership check): 2278.

## Fixed in this ticket

- `semio-framework-job-return-budget` (`🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️packages/🦀️rust`): `[[test]] scope-quote` was already attached, but the package was only a path dependency of root members while its `workspace` key pointed at `🧰️framework` (6 `..` instead of 7). Now: key corrected to the root (7 `..`), listed in root `Cargo.toml` members, moved from `🧰️framework/Cargo.toml` members to its exclude list (the pattern of the 757 other framework packages that are root members). Verified by running all 11 `scope-quote` tests and the 3 `origin-birth-layout` tests (all pass).
- `semio-os-store-document` fold-quote verdict test file: no longer reported as unreachable by this audit.

## Packages with tests that are in no workspace

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded` (3 test files): excluded. Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION/f2-obj-scratch/obj-scratch` (1 test files): not a member (not listed, no path-dependency from a member). Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/pack-error-producer-proposal/prod-drafts/🧰️framework/🔨️modules/🎒️pack/⚠️error/📦️packages/🦀️rust` (3 test files): workspace key resolves to no workspace manifest. Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/pack-error-producer-proposal/prod-drafts/🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust` (10 test files): workspace key resolves to no workspace manifest. Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️11/CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/pack-error-producer-proposal/prod-drafts/🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust` (2 test files): workspace key resolves to no workspace manifest. Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H196/p3/wk/📦️packages/🦀️rust` (1 test files): workspace key resolves to no workspace manifest. Owner: ticket scratch or `semio-framework-native-build-admission` owner for the `embedded` package; ticket scratch is not built by design.

## Test-bearing packages that are members of a non-root workspace

Owner: the workspace that lists them. Counts by (area, dev-dependencies or `[[test]]` present):

- 🧰️framework [🧰️framework] dev-deps/targets=True: 399
- ✏️s [️stdio/🗿️artifacts/🧿️semio] dev-deps/targets=True: 133
- 🌎️hub [🌎️hub] dev-deps/targets=True: 91
- ✏️s [🗿️artifacts/🧊️generation3d] dev-deps/targets=True: 65
- ✏️s [/🏙️bim/🗿️artifacts/🏢️model] dev-deps/targets=True: 50
- ✏️s [/🗄️stdio/🗿️artifacts/📖️pdf] dev-deps/targets=True: 48
- 🧰️framework [🧰️framework] dev-deps/targets=False: 45
- ✏️s [✏️s/🔌️plugins/🔋️energy] dev-deps/targets=False: 40
- ✏️s [ayout/🗿️artifacts/📏️layout] dev-deps/targets=True: 37
- ✏️s [/🗄️stdio/🗿️artifacts/🏗️ifc] dev-deps/targets=True: 34
- ✏️s [l/🗿️artifacts/📸️remodeling] dev-deps/targets=True: 32
- ✏️s [draw/🗿️artifacts/🖍️drawing] dev-deps/targets=True: 32
- ✏️s [🗄️stdio/🗿️artifacts/🧊️gltf] dev-deps/targets=True: 31
- ✏️s [energy/🗿️artifacts/🔋️model] dev-deps/targets=True: 29
- ✏️s [energy/🗿️artifacts/🔋️model] dev-deps/targets=False: 28
- ✏️s [✏️s/🔌️plugins/📕️norm] dev-deps/targets=True: 26
- ✏️s [/🧩️puzzle/🗿️artifacts/◻️2d] dev-deps/targets=True: 26
- ✏️s [aster/🗿️artifacts/🖨️raster] dev-deps/targets=True: 25
- ✏️s [🗄️stdio/🗿️artifacts/📐️step] dev-deps/targets=True: 20
- ✏️s [ns/📐️cad/🗿️artifacts/📐️cad] dev-deps/targets=True: 18

Note: `repo test-rust` ran a `🧰️framework` member (`semio-framework-job-return`) past the membership check; its target `original-continuation-view` then failed on `required-features = ["testkit"]` because `test-rust` passes no feature flags. Owner: `repo test-rust` (tool) / job-return package. Not fixed here (tool change).

## Orphan test files in `🧰️framework` containing tests (owner: the module folder shown; review whether a `[[test]]` target or `#[path]` mod is missing)

- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🌀️support/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🌀️support/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🌱️birth/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🎟️demand/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧪️tests/🧮️plain-elements/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🧪️tests/actual.rs`
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⛽️work/cursors.rs`
- `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🔒️immutable/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/📦️bytes/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🌱️grow/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧾️blockers/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎰️run-slots/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/👁️observed-tree/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💤️idle-grant/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔑️exclusive-key/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪨️unit-peak/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🌿️current/🧪️tests/physical.rs`
- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧪️tests/🧭️ancestry/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🖥️host/📥️input/🎟️admission/🔗️commit/🧪️tests/🔗️commit/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🏭️producer/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/📨️presence/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/intrinsic.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/work.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🧬️intrinsic-bytes/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🧾️record-list/🦀️.rs`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model/🧪️tests/stage.rs`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model/🧪️tests/work.rs`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧩️artifact/🫴️receiving/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🫙️prefix/🦀️.rs`
- `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧵️composition/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️source/🛡️guard/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎚️config/🚪️io/📝️text/🧪️tests/🧬️representation/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/✏️set-default-editor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/✏️set-default-editor/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🌱️directory-create-space/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🌱️directory-create-space/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🏷️directory-rename-space/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🏷️directory-rename-space/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/👁️set-default-viewer/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/👁️set-default-viewer/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/👥️directory-upsert-member/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/👥️directory-upsert-member/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🔓️directory-set-visibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🔓️directory-set-visibility/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🔗️directory-share-link/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🔗️directory-share-link/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗃️open-artifact-with/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗃️open-artifact-with/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗑️directory-delete-space/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗑️directory-delete-space/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗿️open-artifact/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🗿️open-artifact/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🚷️directory-remove-member/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🚷️directory-remove-member/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🧹clear-default-app/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🎮️commands/🧹clear-default-app/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🪶️sqlite/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🪶️sqlite/🫴️native/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🪶️sqlite/🫴️semantic/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🪪️checkpoint-identity/🎟️original/pin-fields.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/🧪️tests/🔐️lease-publication/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/📏️birth/🧪️tests/📥️snapshot-input/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🪪️member-facets/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🔌️client/🌐️document-http/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🔐️descriptor-digest/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪪️artifact-hash/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🌐️browser-actor/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/📌️document-check-in-v1/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🪪️identity/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🧪️tests/🧬️mutation-laws-mutations-add-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/⚔️conflict/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/📇️identity-records/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/📋️records/📦️paged/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/📋️records/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/📨️message/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️origin/🔣️json/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🗜️deflate/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧵️edit/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧾️metadata/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧾️operation/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🪪️identity/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🧬️mutation-laws-mutations-add-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🧬️mutation-laws-mutations-add-missing-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🧬️mutation-laws-mutations-add-observed-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🧬️mutation-laws-mutations-add-rejected-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🧬️mutation-laws-mutations-add-unchecked-counter/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📡️scene/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️failure/🧪️tests/fault-batch.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🎟️receipt/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧪️tests/📋️child-row/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/⌨️typing/🎟️original/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/⌨️typing/🎟️original/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit/🌐️http/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit/💾️storage/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit/🚂️host-runtime/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit/🧰️compute-pool/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️native-io-unit/🦀️.rs`
- `🧰️framework/🛍️products/📓️print/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/📥️native-fixtures/🦀️.rs`
- `🧰️framework/🛍️products/📓️print/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/📨️frames/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🔑️key/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🪟️windows/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🪪️identity/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🧪️tests/physical.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/⌨️command/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/⏱️tick/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/💾️store/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/📍️queue-position/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🚦️queue/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🤝️handoff/🔐️authority/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🚧️faults/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/🧪️tests/🦀️.rs`

## Orphan candidates in `🧰️framework` without `#[test]` (mostly fixtures read by `fixture_text!`/`include_str!`; only owners can confirm)

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧷️assembly/⏳️lifetime`: 10
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests`: 8
- `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit`: 4
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🧪️tests`: 4
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema`: 3
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact`: 1
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧪️tests/📦️unpublished-owner/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🧪️tests/🕸️web-mercator-tile-oracle/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🧪️tests/📥️admission`: 1
- `🧰️framework/🔨️modules/🌱️value/🔗️read/🎟️work/🧪️tests/effect.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/🧪️tests/🥣️companion/🔗️read/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/🧪️tests/🥣️companion/📝️shared-utf8/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/🛫️encode/🧪️tests/♻️close/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧪️tests/⏱️work/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/📦️storage`: 1
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🗂️map/🧪️tests`: 1
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/bank.rs`: 1
- `🧰️framework/🔨️modules/🧮️expression/🧪️tests/📜️conformance/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🖼️image-described/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🚫️image-description-required/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🏃️host/🪟️windows-read`: 1
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/⌨️tui-terminal-mouse/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/⌨️tui-terminal-keys/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/⌨️tui-terminal-streams/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🌳️tree-emphasis/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/📏️text-width/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🖱️pointer-routing/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🖼️chrome-emphasis/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🔬️charts/🦀️.rs`: 1
- `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🎞️render-equivalence/🦀️.rs`: 1

## Plugins (`✏️s`), `🏅️standards`, tickets

- `✏️s` plugin trees: 626 candidates; `🏅️standards`/oracles/guest trees: 615 (excluded workspaces by design, built by their own generator pipelines); tickets: 531 (scratch, not built). Owners: plugin owners for `✏️s`, the codec pipelines for `🏅️standards`.

## Remaining work (not done here)

1. Triage the framework list above; each needs either a `[[test]] path` entry or a `#[path] mod`, in its owning package, plus the package being a root member when it has dev-dependencies.
2. `repo test-rust` should pass `required-features` for `[[test]]` targets, or the affected targets should drop `required-features`.
3. Decide whether the 545 packages that are members of `🧰️framework/Cargo.toml` only should migrate to the root workspace (the pattern used for the other 757).

## `repo test-rust` and `required-features` (fixed)

Defect: the selection named the package and target but passed no feature flags, so a `[[test]]` with `required-features` (for example `semio-framework-job-return`'s `original-continuation-view`, `required-features = ["testkit"]`) was skipped or failed. Remaining-work item 2 above is resolved by passing the features, not by dropping them.

Fix (implementation under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/`, schema first):

- Schema `🧬️schema/🔣️.json` and policy `🔣️.json`: `cargo.features` (`--features`); `Selection.features` and `Part.features` (required arrays); `Vectors.features` (package to target to feature names).
- Discovery reads `required-features` of each `test` target from `cargo metadata` (TS `testRustPackagesV1`, Rust `packages`); the selection carries the features of its integration target only (the library selects none).
- Command line: one `--features` after the target, listing every part's features qualified as `<package>/<feature>`, de-duplicated in part order. Merged runs therefore stay deterministic: the same package and target always yield the same features, and a package never enables another package's features, so no group split is needed and the merge group key is unchanged.
- Implementations kept in step: `🟦️.ts`, `🦀️.rs`, `⌨️command/merged.rs` (part copy), the Python oracle `🧪️tests/🐍️.py`.
- Tests: vectors `required-features-of-one-target` and `merged-packages-qualify-their-own-features` plus three selections (gated, ungated, library); a TS test that writes a manifest with `required-features` and reads it through Cargo's own TOML parser; a TS test for per-package qualification; Ajv validates the vectors against the schema; the Python oracle and the Rust unit tests consume the same vectors.

Verification:

- `repo test-file` on `🧪️tests/🟦️.ts` (17 tests, including Ajv, the Python oracle and the Cargo-manifest test) and on `map-test-routing` (1 test): passed.
- `repo test-rust` of the four `semio_framework_repo_test_runner::test_rust::tests::*` vector tests: 4 passed.
- `repo test-rust semio_framework_job_return::original_continuation_view::continuation_view_preserves_complete_original_causes_across_return_receiving_and_insertion`: the target now builds with `testkit` and runs (`Running ../../👁️view/🧪️tests/🦀️.rs ... original_continuation_view`), which it could not before. The test itself FAILS at `👁️view/🧪️tests/🦀️.rs:15` with `assertion failed: ready` (the caller never became ready within `maximumTurns`). That is a product defect independent of this fix and is left open.
