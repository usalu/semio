# Plugin worker ticket test repair

The ticket test imported the removed `ensurePluginWorkerV1`. Current production `createHubPluginSource` calls `requirePluginStoreControllerV1` in the same capability owner. That contract requires the root registration to remain stable, its active worker to equal the controlling worker, a successful exact capability acknowledgement, and a bounded deadline. This is a stale ticket test, not evidence of a current production export regression.

Updated only `wfc-plugin-worker.test.ts` to use the current owner and a realistic stable registration with an active controller. It retains cases for existing compatible worker, dedicated registration, wrong acknowledgement, stalled lookup deadline, and retry after transient registration failure. Expected refusal text follows the current owner. The production capability suite independently validates its language-neutral wire fixture against the schema with Ajv and executes the real service-worker bundle.

Both focused suites passed via `repo tools exec --light bun -- test`: 7 tests, 43 assertions, run `20261228T110120731Z-46703-os2it9`. No production source, compiler, or external fleet worker was changed.
