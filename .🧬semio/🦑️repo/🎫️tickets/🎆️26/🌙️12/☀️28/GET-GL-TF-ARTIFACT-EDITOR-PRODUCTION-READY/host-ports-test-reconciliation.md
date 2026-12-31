# Host-port test reconciliation

Four failures from the prior focused run reflected stale test assumptions. The model estimator counts unique backing buffers, not scene-object overhead, and returns limit + 1 when the cutoff is crossed; the neutral SQLite-backed estimate suite independently checks both rules. Updated the older shared-resource assertion to use the exact buffer sum and cutoff sentinel.

The sphere and cone neutral fixtures now call their current sectionSphere and sectionCone contracts directly, preserving the existing Three.js tessellated intersection oracle and Ajv fixture validation. The fit fixture now expects the certified SphereBand frame and radius returned by decodePayload; its independent tessellated affine bounds checks remain unchanged. No legacy export was added.

Rerunning the same eight focused Bun files passed 42 tests with 4,098 assertions; output is in `🗑️generated/host-ports-tests-reconciled.log`. No additional production defect was found in these four failures.
