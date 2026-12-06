# EN 1992 Editor Integration Fix (2026-12-04)

Status: partially fixed, not yet verified by a test run.

## Root causes
1. Duplicate series ids (`every_bundled_asset_evaluates_projects...`, `the_flat_slab_palette_example...`): `Diagram2d::ids()` shares one namespace across series, markers and annotations. In `concrete-properties:<grade>` the series `fcm`/`fctm` collided with the markers `fcm`/`fctm`.
   Fix: series ids are now `{key}-line` (`fck-line`, `fcm-line`, ...) in `🧵️material-laws/🦀️.rs` (scene/📈️diagrams). No other code references the old series ids. Other diagrams may have similar overlaps; the test stops at the first, so a rerun is needed.
2. DSL asset drift (`every_palette_document_round_trips...`, `regen_dsl_and_pack_assets...`): the DSL printer emits `C30/37` bare, while the committed `rc-building-showcase` DSL asset has it quoted (42148 vs 42118 bytes). The codec is considered right; the assets must be regenerated via `SEMIO_UPDATE_GOLDEN=1` on `regen_dsl_and_pack_assets`.
   NOT yet done: two bless runs (logs `🗑️generated/en1992-bless2.log`, `en1992-bless3.log`) were SIGKILLed by the host memory warden (swap-used danger) in the snapshot phase; an earlier run died on another agent's broken repo tooling edit. The asset still contains quoted `"C30/37"`.
3. Slow remedy-law test: not re-run.

## Files changed
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📈️diagrams/🧵️material-laws/🦀️.rs

## Verdicts
None: no test completed after the fix.

## Next
Rerun when host swap is calm:
`SEMIO_UPDATE_GOLDEN=1 SEMIO_OFFLOAD=never SEMIO_COMPILER_PARALLELISM=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-en1992-editor --test integration regen_dsl_and_pack_assets -- --nocapture`
then confirm the assets changed in the live tree (the run reads a snapshot), then the full `--test integration` without the env var.
