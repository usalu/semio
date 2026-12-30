# Block2D editor source boundary

The editor now groups handle-kind, compatibility-rule and selection commands into three family source files; `commands` reexports each original module name. Nine prior sources became three, preserving their bodies as inline modules. Their sources used no relative module paths or includes. The exact WASI scanner reports 29 source files, 201293 active bytes and 3131 active lines (`20261229T195255008Z-68926-7uu9u6`). Rust parsing passed for all four changed files (`20261229T195234204Z-64265-wrveia`). Typechecking and execution remain unverified; no heavy build was launched.

## Block5D candidate

`✏️editor/🧩️entities/🦀️.rs` contains 30.7 KB of typed domain editing. Its non-UI portion uses the existing model, mutation leaves and `schema::next_id`; only the final `created_emit` needs editor config and interaction constants. The already-required Block5D schema crate owns model, aggregate mutations and `next_id`, and checked grip and representation leaf manifests do not depend on schema. The domain portion could move to a schema-owned module with `created_emit` remaining in the editor, provided all mutation-leaf graph edges and the schema source limits are checked first. This would require schema manifest and lock updates, so no change has been made.

## Block5D domain planner move

Moved the pure entity planner to `🧬️schema/🧩️entities/🦀️.rs`, retaining the editor module API through public reexport and leaving `created_emit` plus existing neutral-fixture tests in the editor. Six existing mutation leaf dependencies were added to schema; their manifests depend on model/diff, not schema. Updated the schema package entry in Block5D, Hub and Block bridge locks. The source closures now measure schema 2 files / 35910 bytes / 766 lines (`20261229T195839232Z-28690-limrr7`) and editor 29 files / 275546 bytes / 4199 lines (`20261229T195839232Z-28689-por3id`): editor remains above 262144 bytes pending independent extraction. Rust syntax and TOML/lock edge assertions passed (`20261229T195854682Z-31031-8q8lak`); typecheck and fixture execution remain unverified.
