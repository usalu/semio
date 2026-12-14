# Inference quick drift (2026-12-13)

Both failures were stale tests; the code and schema were right. Only the test file changed.

1. `declared_inferences_for_artifact` on an unknown id returns NotFound (not retryable). It delegates to the workspace `/schema` resource, and the workspace law `reading_a_missing_artifact_is_not_found_for_every_sub_resource` says a missing artifact is NOT_FOUND. The test now expects NotFound and is renamed `..._is_not_found_for_an_unknown_id`.
2. `InferenceGetInput` has `additionalProperties:false` and does not declare `cancellationId`. Only `InferenceRunInput` does, because run is the only call that can be cancelled and `inference_get` is a read. The test's extra argument was a leftover from the run scope, so it was removed.

No schema, generated type or mirror changed.

Result: `inference_quick::` 36 pass, 0 fail.
Backup: `🗑️generated/flight67-backup/inference-drift/quick.rs`.
