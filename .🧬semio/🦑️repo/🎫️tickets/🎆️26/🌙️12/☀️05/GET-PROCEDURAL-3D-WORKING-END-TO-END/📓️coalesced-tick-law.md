# Coalesced Tick Law Failure

Law: `a_coalesced_tick_parks_a_whole_wave_and_paints_every_member_computing` in
`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🔁️extension-bridge-and-chain-census-laws/🦀️.rs:117`.

## Cause (code regressed, law is still correct)
`evaluate_cold_step_with_seeds` (`🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs`) stored the parked wave in
`self.pending_extension_evals`, then opened the publication via `begin_eval_publication`, which creates it with
`pending: Vec::new()`. `baseline_publication_step` (`✏️host-authoring/📊️evaluation-baseline-and-publication/🦀️.rs` ~l.158-162)
moves the live `pending_extension_evals` into the retired displaced owner and restores `owner.pending` (empty). So after
`settle_baseline` the wave was gone (`left: []`). Only `prepare_preview_evaluation` carried the wave in the publication,
so the bare `evaluate_cold_step` path (used by the law) lost it. Introduced by the publication-owner refactor
(commits 48e47561a9e, 1bae6115bc5, 4dab415ed90, 01324745f80; `git log -S'publication.pending = std::mem::take'`).

## Change
The evaluator step itself now moves the wave and remaining rows into the pending publication; `prepare_preview_evaluation`
no longer repeats it.

Edited: `🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs` (under the flow host crate).

## Verify
`repo cargo --store=shared --configuration=prototype -- test --manifest-path <flow-host>/Cargo.toml -p <flow host crate> a_coalesced_tick_parks_a_whole_wave`
Not compiled or run.
