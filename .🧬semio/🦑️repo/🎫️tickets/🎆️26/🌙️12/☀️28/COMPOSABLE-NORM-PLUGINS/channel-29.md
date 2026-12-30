# Norm descriptor channel 29

Updated the six Norm owner JSON and canonical pack descriptor pairs from channel 28 to 29. `channel-29.ts` decodes and checks each original pair, preserves its exact integer carrier, re-encodes with the canonical pack codec, and verifies all resulting semantic pairs before writing any. The Norm site scope-render fixture derives its channel from `APP_CHANNEL_VERSION` and needed no change.

`repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/COMPOSABLE-NORM-PLUGINS/channel-29.ts` succeeded for all six pairs.

`repo tools exec --light bun -- test ./🌎️hub/🧪️tests/🔄️catalog-live/📋️index/norm.test.ts`: before the change the first case rejected norm-energy's channel; afterward the first case passed with 41 total assertions, while the second failed because bootstrap claims still rejects the new execution protocol against `DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1` in `🌎️hub/🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts:160`. That global verifier is outside this change's scope.

With `SEMIO_TEST_ARTIFACT_DIR` set to this ticket's generated directory, `repo tools exec --light bun -- test ./🏢️semio-tech/📕️norms/📇️catalog/🧪️tests/scope-render.test.ts` passed (1 test, 4 assertions).
