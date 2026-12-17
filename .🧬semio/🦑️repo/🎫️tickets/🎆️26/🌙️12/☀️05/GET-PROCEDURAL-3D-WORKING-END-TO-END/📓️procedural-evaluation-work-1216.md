# Procedural Evaluation Work

The active Flow evaluation wrapper loops up to 512 single transitions per turn. Its neural phase delegates to BudgetedEvalState::step, and its own remaining phases use StepContext::with_original_effect. Both owners receive the performed-work count, but currently debit local fuel only for a transition reporting retained movement or failure with zero measured work.

StepContext::with_original_effect_at copies fuel_remaining into its read-only OriginalJobWorkRecipient, settles the original work effect, and returns the performed receipt. It never writes the count back to fuel_remaining, work_units_spent, or the Source return budget. The direct BRep operator and other explicit effect callers use consume_work after receiving the measured count. Neither of the two outer evaluator closures can mutate StepContext while its effect runs, so debiting the returned count there does not repeat a caller-side debit. The existing one-unit charge remains needed for movement or refusal from branches whose underlying cold step does not use this effect.

The existing fixture-driven native neural evaluation test now captures remaining fuel before and after the real step and records any retained progress with zero debit. It reports its verdict after funded owner cleanup. This replaces a source-string test that only checked the zero-performed fallback. The test-only source is ready; the production accounting edit remains held while the real composed 2D SVG witness compiles live inputs.

Separately, this correction does not give arbitrary operators an exact close-Work quote. Schema and Math can delegate the selected owner. BRep coverage is partial and Mesh/SessionCapture still need their own exact quote before retiring the evaluator’s fixed cancellation estimate.

## 12:29 UTC

The neural and outer Flow owners now debit the measured effect Work and retain their existing one-unit charge for measured-zero transitions that move retained state or return an error. Both production edits landed after their respective crates were compiling in the composed SVG witness. The composed witness tests committed SVG and history with the earlier accounting. The new focused native evaluator and Flow regressions remain to run.

SessionCapture now obtains selected Work from its nested jobs and controlled family owners under the corresponding lock, with exact and short grants in the fixture. The language-neutral session fixture and three SVG character-data vectors were independently validated in 20261216T122753925Z-85937-0gqsun. Saxes round-tripped the authored mixed scripts, XML delimiters and carriage return. This is separate from pending native DrawingStore SVG and SessionCapture regression execution.
