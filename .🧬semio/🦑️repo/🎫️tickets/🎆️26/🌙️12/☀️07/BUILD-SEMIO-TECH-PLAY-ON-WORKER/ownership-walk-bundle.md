# Ownership Walk Bundle Failure

Play run `20261208T185434253Z-51769-3gicaf` failed bundling because the dependency storage caller imported `ownershipWalkCheckpointedV1` but its walk module did not export it. The caller supplies the elapsed duration of saving an ownership index.

The walk now exports the transition, advancing the checkpoint timestamp by the save duration while preserving report timestamps and counts. This makes the next checkpoint interval start when the previous save completes; a long save therefore does not immediately trigger another save. The language-neutral fixture includes a checkpoint taking longer than the interval and a subsequent checkpoint after a full interval. The independent Python oracle and implementation agree.

The focused test first reproduced the missing export (`20261208T194437953Z-61075-n6w2sb`), then passed five tests with 27 assertions (`20261208T194447851Z-61225-fb0iwc`). The unrelated duplicate object keys were assigned separately and are outside this change.
