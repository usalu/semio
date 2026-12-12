# Lane TCF: remaining typecheck errors (12/11)

## Done
Re-run at start: 8 errors (authorizers 4 and some others were fixed by peers meanwhile).
- host-capacity decision `formatHostCapacityV1`: removed the three names `statusSpare`, `statusLimitAvailable`, `statusLimitBudget` from the name union (no schema message, no caller anywhere). Schema `HostReason` enum and `Messages.reasons` (en + de) gained `lane-loan`, which the decision code and `describeHostReasonV1` already used.
- native-build `growth`: `nativeImageShardCapBytesV1` takes only `maximumImageBytes|volumeBytes`; the extra `headroomPercent` in the platform-cap call was removed.
- mcp `green`: `recordedGreenContractsV1` hashes the binary once and returns `undefined` when it cannot be read (was `string|undefined` passed as string).
- fleet-status command: `summary.originSections` does not exist in the schema; the Rust twin allows `--origin` with any `--section` and renders every section for origin alone. The TS stale allow-list check and its use were removed to match.
- shared-worktree tiers: `PublishObservationV1` split into three members so `state` narrows to `attested`.
- replica: `applyOrderV1` return type `Int32Array<ArrayBuffer>`.
- Dead code: `sliceUnmeasuredBookingV1` deleted from slice-pool `limit` `.mjs` and `.d.mts`, plus test dir `resident/tests/🌫️unmeasured-booking` (min-semantics contradicting wired `sliceUnmeasuredShareV1`); no other references remain outside ticket notes.

## Verified by
- `repo typecheck --local --all-errors` on the resident scope (same as RSD): passed, 284 files, 0 errors, 0 declaration drifts (after all edits, incl. replica return type and tiers split).
- `repo test-file`: host-capacity decision 3/3, lane-loan 1/1, mcp green 5/5, native-storage growth 13/13, resident unmeasured-share 2/2, fleet-status 48/48.
- tiers suite: 200 pass, 1 fail, "checked-in project settings register the hook command": the test ran in the `.lv/o/3f08/s/repo-6` replica copy and its `.claude/settings.json` has no `hooks.PostToolUse`; the real `.claude/settings.json` has it. Not caused by this lane (type-only change in tiers); environmental.

## Not done
- Nothing left in the 12; no `--all-errors` run beyond the resident scope.

INSTALL REQUEST (TCF): runtime changed in mcp `green` (`recordedGreenContractsV1` undefined guard), host-capacity schema (`lane-loan` reason + messages), fleet-status TS command (origin+section); the rest is type-only. Low priority.
