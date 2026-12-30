# 🔏️ Installing a change of the build admission protocol (for the second batch)

## What happened (23 December, group A, attempt 3)

`queue-fields.patch` changes the wire definitions of the admission schema and the digest its scheduler manifest declares (`437500c3daf4` to `d5c041d15e97`; computed from the patched schema, both agree). `install-a.sh` compiled the preflight, then the release build refused: `Running broker protocol 437500c3daf4 differs from selected compiler source generation d5c041d15e97` (run `20261223T122423495Z-45064-moy1v4`). `queue-fields` and `red-fixes` (which needs it) were left out of group A.

## Why

- The `repo` tool does not run the live tree. It runs a sealed snapshot of its own implementation; the run log opens with `The live tree has 3 change(s) that are not promoted ... running the sealed snapshot 4a5d00117eb8`.
- The build compiles the patched live tree. `requireAdmissionProtocolAtManifestV1` (`native-build/🎟️admission/🔏️protocol/🟦️.ts`) requires the running code's digest to equal the one the selected manifest declares.
- So a protocol change cannot be built by the snapshot of the previous protocol.

## What `SEMIO_REPO_SEAL=promote` does (read in the code, not tried)

- Modes are `sealed` (default) and `promote` (`🏗️build/🏛️sealed/🔣️.json`). `promote` stages the live tree as a new sealed snapshot and runs it; the message of the tool says changes reach no command until a landing or this switch promotes them.
- The snapshot lies in `.🧬semio/🦑️repo/⚡️cache/implementation/` (ignored by git, `.gitignore` line 46), so every `repo` command of every session in this checkout runs it afterwards. The policy keeps two previous snapshots (`keepPrevious`).

## Who takes it over: not proven

- The patched source itself replicates to other machines as soon as it is in live, with or without promotion.
- Fleet workers adopt a promoted native release of their tree before they compile (`adoptPromotedNativeForWorkerV1`, called from `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`). Whether a promotion or a `repo-mcp:install` here makes another machine take over the new protocol was not established. Settle this first: a machine that keeps the old protocol and shares a broker or a store with the new one is the risk.

## Going back

Undo the patches (`build-pause.ts --undo=all --run=<folder>`, prove with the file hashes taken before), then run one command with `SEMIO_REPO_SEAL=promote` again so that the restored tree becomes the snapshot. The binary goes back with `install-a.sh --back`. Nothing of this was tried.

## To decide for the second batch

1. Establish who adopts a promotion or an installed binary of this machine (fleet worker adoption, `repo:install` of others).
2. Choose a moment when no session builds on this machine: promotion changes what all of them run.
3. Rehearse on a copy checkout (`SEMIO_INSTALL_ROOT`) including the promotion and the way back.
4. Check before the build, not at its end: digest of the patched `🎟️admission/🧬️schema` against the manifest and against the digest of the running snapshot.
