# Ground South Override Skip

The staged no-row frontier requires the original New-wall authored thermal override proof, the exact source-bound wall occurrence and the preceding wall authoring receipt. It retains the graph nonce, skipped wall ordinal, occurrence product ID and previous row tail without appending an IFC row. The next derived wall group accepts the skip only for the next ordinal. Its frontier verifies the retained predecessor row still exists; ordinary append logic checks the live tail when each row is committed.

The fixture completes the original ordinal-16 override scan, checks that the no-row frontier stays at #5188, and then publishes the independently supported ordinal-17 spine group #5189–#5191. It also checks denied and one-item turns. All staged writer, adapter and fixture postimages parse with rustfmt; no compiler or fixture has run.

The writer follows the existing cross-crate `Ifc*Source` trait pattern. The staged BIM adapter requires the retained `OriginalAuthoredWallThermalOverride` and checks the actual New phase, but the public writer trait remains externally implementable; a stronger sealed-receipt policy would require a shared non-forgeable carrier.
