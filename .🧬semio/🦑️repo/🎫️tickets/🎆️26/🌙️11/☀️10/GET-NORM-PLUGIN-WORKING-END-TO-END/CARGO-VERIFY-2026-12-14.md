# Cargo Verify (2026-12-14)

All commands ran through `repo cargo --store=shared --configuration=prototype`, one at a time, from the workspace of the crate.

## Step 1: crate checks (`check --tests`)

| Command (crates) | Result | Fix |
|---|---|---|
| en1998: formulas-catalogue, `-inputs`, `-evaluators`, `-evaluators-tank`, `-evaluators-pipe` | exit 0 | none |
| iso16757: `field-meta`, `handcrafted`, `spec-trace`, `editor` | first exit 101, then exit 0 | editor handcrafted test used the private `crate::selection_draft::PATH` from the integration crate; it now uses the wire path literal `selection.conditionDraft` |
| din16798: `mut-zones-evidence`, `mut-zones` | first exit 101, then exit 0 | evidence crate dev-dependencies now enable `test-support` of `din16798-model` and `-diff` (its serde derives are feature gated) |
| vdi3805: `inferences-check-evidence`, `-sheet-checks`, `inferences` | first exit 101, then exit 0 | `PART_18_PROJECT` is defined in the sheet registry but was missing from the `pub use` of the model snapshot root |
| dashboard `journey-driver` and `journeys` | first exit 101, then exit 0 | `🏋️load/🦀️.rs` used `terminal::ENTER` with only `Terminal` imported; now `use crate::terminal::{self, Terminal}` |
| flow: `semio-os-flow-host-authoring-plans`, `-clusters` | first exit 101, then exit 0 | laws test of authoring-plans lacked imports of `first_input_port`, `first_output_port` (host-ports) and `retire_flow_mutation` (artifact-flow); added as `#[cfg(test)]` imports |

No lock or registration error occurred; the hand-patched lock files were accepted.

## Step 2: en1990 `test --workspace --no-fail-fast --parallelism=1`

NOT VERIFIED. Run 1 compiled partly, but the compiler broker refused admission of several units after 120 s (`admission-tempfail`), so no test ran. Three further attempts ended with exit 2 before compiling: the capacity gate reported 2112 MB needed, 1249 MB above the floor available (11.8 GB held by other applications and the running release acceptance). No rustc diagnostic was produced. The last known result stays 351 passed, 6 failed; the edits in the en1990 reports (mutation `rich_base`, `copyBytes` 16384, arena fixture, `close_original_source_effect_step`) remain uncompiled.

## Step 3: en1991 golden bless and full run

NOT RUN: same capacity blocker, and step 2 must finish first (one cargo job at a time). Pending: bless with `SEMIO_UPDATE_GOLDEN=1` and filter `regen_dsl_and_pack_assets_match_the_codecs_or_bless` only after diffing the DSL golden (6471 vs 6475 bytes) against the pre-bless copy, then a full run.

## Next

When memory is free: `repo cargo ... -- test --workspace --no-fail-fast` in the en1990 workspace, then the en1991 steps above.
