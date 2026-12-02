# Repo Capture Lane Churn

## Cause

Not lane churn. The failing path `~/.l/3f08/s/repo-3/.storybook` was never edited by anyone: it did not exist in the lane.

- The command runs in a child whose checkout is its leased snapshot lane (`repo-3`), as designed. The lock, receipt and lane belong to that run, and no sibling lane is walked.
- The snapshot closure policy (`🏗️build/📸️snapshot/🔣️.json` `roots`) listed only `🧰️framework`, while the land overlay policy (`🚉️land/🔣️.json` `overlay.roots`) lists `🧰️framework` and `.storybook`. So `main` and every lane lack `.storybook` (`main.manifest.json` has no such entry).
- `🎛️commands/🛠️dev/🟦️.ts` in the tool closure has `import("../../../../../../../.storybook/📖️stories/🧭️coordination/🟦️.ts")`. The authorizer walk (`captureNxAuthorizerSourcesV1`) follows it, hits ENOENT in the lane, and `membershipChangeV1` classifies every ENOENT as "the live tree moved". It restarts the walk 6 times (the inner retry), then 4 times (the outer one). Each walk is about 2100 files, which gives about 17 minutes and then "kept changing ... (it vanished)". The path is permanently absent, so it can never converge.
- The lane being retired (`repo-3` is gone now) is only the end-of-run `snapshotPruneV1` after `release()`. It is not the cause.

## Fix

Make the lane hold every root the tool closure reads, and make a changed closure rule reach the persistent base immediately.

- `📸️snapshot/🔣️.json`: `roots` gets `.storybook`, the same roots as the land overlay.
- `📸️snapshot/⏩️advance/🟦️.ts`: the base state stores a `closure` key (hash of roots, rustRoots and excludedSegments). A state saved under another rule forces a full verification at the next acquire (before, a new root only arrived at the next 30 minute verification, because the journal path filter `snapshotInClosureV1` ignored it).

## Tests

- `📸️snapshot/🧪️tests/🟦️.ts`: the closure rule covers every land overlay root and Rust root.
- `📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`: a root added to the rule is verified whole at the next acquire and lands in the lane.
- `bun test` of both files: 35 pass, 0 fail.

## Verification

Tool TS is read live at each invocation (no rebuild or bootstrap needed). `🗑️generated/views-stall/native-5.log` (one run of `window_view_actions_settle`): the base was verified whole (44609 files, `.storybook` included), `build:source-admission` passed, and the run reached `build:implementation-source` after 51 s in total (before: 17 minutes, then failure). The run then stopped on a different error: `Internal error: Bounded physical current reset intent required (reference 47101125)`. It is unrelated to capture, and probably comes from concurrent edits to the repo tool by other agents (another agent was mid-refactor of `📸️snapshot/🔒️lease`, which briefly broke the `snapshotAliveV1` import). The cargo test itself has not compiled yet.
