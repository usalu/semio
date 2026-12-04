# Cargo Launcher Health

The live Cargo launcher imported successfully through the registered Bun runtime (`repo tools exec --light bun`) without a missing export or module boot error. No production launcher change was warranted.

A focused `repo typecheck --no-importers` was blocked by edit-health waiting for g1-m05 scheduler and cancellation tests, rather than the Cargo launcher. The check was cancelled while waiting. `repo fleet broken held` reported no held changes; `repo fleet broken sweep --once` reported one crate still being edited. Consequently, a current launcher compiler diagnostic could not be independently obtained through the gated typecheck.

## Lock Command Policy

The stored TS7053 diagnostic identified that the request kind included `lock` while the policy schema and authored configuration lacked it. Existing language-neutral fixtures expected `generate-lockfile` and `update` to classify as `lock`, and the live parser rejected both. Restored the required policy key and both commands in the schema; this routes lock operations through the existing `withRepositoryCargoResolutionV1` branch. All 24 existing argument fixtures pass through the registered Bun runtime after the fix. The focused compiler check remains blocked by the unrelated g1-m05 edit-health gate and was cancelled.

## Warden Process Import

`repo capacity status --json --lang=en` initially failed because the Warden loop imported the absent `../📖️process/🟦️.ts`. A concurrent peer created that extracted module before an exclusive create could proceed. The restored functions match the previously inline process and directory behavior, and the Warden sources digest includes the extracted file. Re-running the capacity status command succeeded with exit 0. No Warden file was changed by this investigation.
