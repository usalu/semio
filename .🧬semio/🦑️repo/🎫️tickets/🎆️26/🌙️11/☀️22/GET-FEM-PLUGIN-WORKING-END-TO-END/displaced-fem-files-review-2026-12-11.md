# Displaced FEM files review (2026-12-11)

Source: `displaced-local-files-2026-12-11.json` (17 FEM rows whose displaced copy differs from the current file, 3 equal). Old bytes read from `.cache/f/lost`. Diff direction: current vs displaced copy. Restored hunks were applied with `patch` onto the current file (peer edits kept).

Compile status: `cargo check -j 3 --tests` passes (private lane C:\t\dx) for `semio-s-artifact-fem-2d-editor-model-window`, `-editor-panels`, `-editor` (run in the 2D workspace) and the three 3D counterparts (3D workspace). The FEM plugin crates live in their own workspaces (excluded from the root), so the root workspace's missing member `mcp/🛡️front/📦️packages/🦀️rust` does not affect them; it only blocks root-workspace cargo calls. The synthetic root copy under C:\t\dxw was built (member removed) but not needed.

Box<Patch> vs Copy/bitwise: `fem-command-cost-2026-12-09.md` (Round 2, "Copy fast path in RetainedClone") records the deliberate change: `Fem{2,3}dModelWindowConfig`, its Patch, Update payload and Mutation enum are `Copy` with `#[retained_clone(bitwise)]`, and "`Update.patch` is no longer a `Box`" (base-record clone 219 -> 1 advance, preparation 799 -> 286). The current `Box` files are the stale fleet copy, so the restore is the intentional state and it compiles.

`mcp/🛡️front/📦️packages/🦀️rust`: not in the worktree or HEAD, but the replica store checkpoint `.cache/f/state.ckp` holds its manifest entries (Cargo.toml, README.md, scan, texts, launch, tests). It is published by the fleet and not yet applied here; `replica-status.json` shows origins over the backlog bound (g1-m13, g1-m17, ...), so it is waiting on the backlog.

| File (under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts`) | Displaced hunks | Verdict | Reason |
|---|---|---|---|
| 2d/.../model/🎚️config/🦀️.rs | `Copy` on config/patch/mutation, `#[retained_clone(bitwise)]`, `Box<Patch>` removed (6 hunks) | restored | Deliberate performance change (bitwise retained clone, no heap box); no later edit reverted it deliberately, the current file simply equals the stale fleet copy. |
| 2d/.../model/🎚️config/🧬️schema/🦀️.rs | `Copy` + `retained_clone(bitwise)` on config and patch | restored | Same change, must stay consistent with the config file. |
| 2d/.../model/🎚️config/🧪️tests/🔬️unit/🦀️.rs | `Update { patch: ... }` without `Box::new` | restored | Follows the unboxed patch type. |
| 3d config, 3d schema, 3d config tests (3 files) | same three changes for 3D | restored | Mirror of 2D. |
| 3d/.../interaction/🧭️gumball/🦀️.rs | `#[retained_clone(bitwise)]` on `Fem3dGumballConfig` | restored | Copy struct opt-in, part of the same change. |
| 2d/.../play-app-editor/🦀️.rs | docstring + `Self::DraftMutation` replaced by `NoDraftMutation`, no docstring | superseded | Current is the generic signature with the emoji docstring required by CLAUDE.md. |
| 3d/.../play-app/🦀️.rs | same | superseded | Same. |
| 2d/.../editor/🦀️.rs | import order of `fem2d_*` names | superseded | Cosmetic only. |
| 3d/Cargo.lock | drops `semio-framework-hash`, adds `serde_json` in one package | superseded | Generated; cargo regenerates it from the manifests (the restored dev-dependencies add `serde_json`). |
| 2d/.../model/🧪️tests/🔬️unit/🦀️.rs | `merge_lane` instead of `merge_carrier`; layer count assert and wire-size via `pack_json::Value` | restored | `fem2d_live_visual_layers` returns `Vec<pack_json::Value>`; `Canvas2dScene` implements `merge_lane` for raw payloads, `merge_carrier` expects framed text; the displaced test is the precise one. |
| 2d/.../panels/results/tests/unit/🦀️.rs | `many_sources` inserts load cases inside the load-case block, uses `io::text::snapshot::parse_dsl` | restored | Current inserts text before `combinations [` (outside the block). |
| 3d/.../panels/results/tests/unit/🦀️.rs | same insertion fix | restored | Same. |
| 2d/.../panels/packages/🦀️rust/Cargo.toml | `serde_json` dev-dependency | restored | The included results tests use `serde_json::`; the manifest had no such dependency. |
| 3d/.../panels/packages/🦀️rust/Cargo.toml | same | restored | Same. |
| 2d/.../retained-job-factories-and-preparation/🦀️.rs | `execution_contract_of` override with `fem2d_tool_contract` | restored | Current had a blank leftover where it was; 3D has the override and `fem2d_tool_contract` is otherwise unused by the factory. |
| 2d/.../tests/🔬️app/🦀️.rs | `#[path = "../⏱️command-cost/🦀️.rs"] mod command_cost;` | restored | The 2D command-cost test file exists but was not wired anywhere (3D is). |
| 2d results window config, structure-and-live-layers, viewer model (3 files) | none | superseded | Displaced copy equals current. |

REVIEWED
