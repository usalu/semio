# Spatial rebind ordering review

The same-seed retained branch skips capturing best_so_far when compile_problem succeeds. If the engine replace_problem then returns a refusal, it drops the engine and records the refusal without warm rebuilding; the prior best rows were never captured. A subsequent step with no input is exhausted because nester is absent. Whether that is a correctness defect depends on whether engine refusal is intended to terminate rather than fallback. The focused routing fixture forces the engine replacement to succeed and does not cover this branch.

The seed-changing path captures best_so_far before replacing base, then rebuilds and restates holds; the deferred preparation path deliberately leaves rebuilding to its caller. The step applies pending base before pending holds, and reservation pruning marks cancelled grabs before applying the pending hold. The no-op hold check preserves a matching pending hold; a changed target still causes the job to restage. This inspection alone does not establish a defect in those orderings, nor prove correctness across the complete engine and renderer.

## Refusal follow-up

SpatialNester replacement returns an error only from SpatialProblem.validate in prepare_model_replacement. Mapping is not a refusal source: unmapped or no-longer-valid bodies are filtered while installing the replacement. Nest3dProblem compilation constructs the SpatialProblem but does not invoke its engine validation, so an invalid authored problem can still produce this refusal. The prior hosted code also discarded the engine on refusal. Retaining old best placements would not establish their validity in the rejected new problem. This does not establish a new user-facing regression or justify a change.
