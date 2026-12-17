# Process3d tests clean (2026-12-15)

## Status

Blocked before verification: `check --tests`, `regenerate_example_fixtures` and the model, editor and `interaction_behavior` tests were NOT run. Every `repo cargo` call since 17:00 refuses with `stale-binary-contract`: the tool registry (`🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json`, edited 16:53 by another agent, new `openssh` entry of kind `remote-shell`) is newer than the installed repo binary. The automatic reinstall fails with exit 75 (`repo run repo-mcp:install` cannot promote the live tree: `🌡️host-capacity/🧹️disk-watermark` vanished mid-capture). Retried for about 25 minutes; needs a successful `repo run repo-mcp:install` (other agent's work) before any cargo gate runs.

## Fixes applied (not yet compiled)

- HostCancel: already defined in `🎭️actor/🖼️wire-turn/📬️typed-operation` (edited 16:40, after the last failing run), `tool_contract` re-exports it. No change needed; verify on next check.
- Config crate (restore, newest lost copy `1797273986701-000000-g1-server`): `isolated_piece`, `Process3dOptionalPiece`, `SetIsolated`, `AddContributions`, `extend_contributions_json`, descriptors, diff/inverse. Current file was the same minus these (pure additions). Schema leaves (`🔣️.json`, `🔗️.graphql`, `🦀️.rs`, `🛰️.proto` from `1796968116210-*-g1-m06`, TS patched by hand to keep the newer constructor style) and the isolated-piece unit test restored.
- Host `Process3dMembers` (restore): `members` module and `pub use` in the host lib root, plus the `schema-composition`, `brep-member`, `flow-member` path dependencies (lost copy `1796967942409-*-g1-m06`).
- Workpiece window labels (restore): the nine `profile_*`, `plunge_*`, `route_*` labels re-added to `Process3dLabels` from lost `1796968037886-000019-g1-m06`; no other `labels.<field>` is undefined.
- Store preparation (caller migration): `ValueNotice`/`ValueError::noticed`/`notice()` exist in no lost copy of the value crate (only a re-export line and the Dec 11 host envelope use them) and the current host envelope has none, so the notice refusals were migrated to `ValueError::literal/new` with the HEAD messages; the unused `process3d_notice_fault_of` was removed. The kit notice table is untouched.
- Unrelated framework blocker found on the way: `🍎️image/🧩️shard/🟦️.ts` (overwritten 16:40) had lost `giveBackNativeImageShardsV1`, which broke the `actor-typegen` generator for every cargo run; restored from lost `1797349210514-000000-g1-m08` (the file differed only by the give-back function and its legacy-attach status). Generators ran clean afterwards.

## Next

1. Reinstall repo, then rerun `check --tests --keep-going` over `🗑️generated/catmig-packages.txt` (log `p3dclean-check*.txt`).
2. `SEMIO_PROCESS3D_FIXTURE_DIR=<dir> repo cargo ... test -p semio-s-artifact-process-process3d-model --test process3d_text_snapshot -- --include-ignored regenerate_example_fixtures`, copy `timber` to `🖼️assets/🎬️demo`, `concrete-forest` to `🖼️assets/🌲️concrete-forest`, plate into the const in the text io tests.
3. Model, editor and `interaction_behavior` tests.
