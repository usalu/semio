# Owner Halves Audit

`graph/📥️load/🧩️owner-halves/🟦️.ts` is absent, while the loader and its sibling tests import its question, key, and orchestration API. The split implementation is incomplete beyond that file: the inference declaration promises split modes and `inputEffects`, `EMPTY_OWNER_INPUT_EFFECTS_V1`, `mergeOwnerAdmissionFactsV1`, and the unsplit reference, but the live inference entry exports none of those helpers. Its owner discovery implementation accepts five parameters, ignores split mode/effects, and returns no input effects. Both retained cuts have the same monolithic producer and no owner-halves module.

Creating only a coordinator would leave the graph load calling undefined functions and would not preserve observation and memo semantics. A safe repair requires implementing and testing producer-level split behavior and stable keys together. No source was changed or real graph load launched.
