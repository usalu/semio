# Snapshot live reads: why a live edit aborted `repo run`

## Premise corrected
`repo run` does NOT read only a snapshot. `🏗️build/📸️snapshot/🔣️.json` maps `run` and `run-many` to mode `digest`: the command runs in the live tree and only reports the digest of a consistent cut (the log of `stdio-component-build10.txt` says "This command reads the working tree. Later edits can affect it."). Only `cargo`, `test-file`, `typecheck` and `test` run in `root` mode on the frozen copy (child with `SEMIO_WORKSPACE_ROOT` = snapshot). So under `repo run` every `request.workspace` is the live tree, and `sourceRootOfV1` (workspace unless a `sourceRoot` inside the snapshot is given) legitimately resolves to it. Switching `run` to `root` is a separate architecture change (managed workspaces, nx graph, caches and outputs bound to the live checkout) and was not done.

## Root cause
`captureCargoProfilePolicySourcesV1` (`⚙️configuration/🟦️.ts`) reads the policy Sources (`CARGO_PROFILE_POLICY_SOURCE_PATHS_V1`: constraints and `🦀️profile/🧬️schema/🔣️.json`) from `sourceRootOfV1(request)`. These are the tool's own implementation files, already loaded in memory (the plan holds their digest). In a pinned run (`implementationPinnedV1()`, always the case under `repo run`) a Source that was unchanged at capture was pushed to `expected` and re-read by `recheckCargoProfileSourceV1` before and after every compiler step. A peer editing the schema meanwhile made that recheck throw `concurrentEditV1("length"| "bytes")` ("Another process kept editing ... (its length changed)"), the build-rank error aborted `build:nx-command` (typegen export) and the whole command restarted with a fresh 30-60 min graph read. The fixture even pinned this as intended ("another pinned producer still checks its capture" -> drift). Only a descriptor-emitter Original skipped the recheck.

## Fix
`captureCargoProfilePolicySourcesV1`: a pinned run (any producer) keeps the policy it loaded.
- no recheck is registered (nothing to abort on a later edit);
- a Source edited before capture, torn, or momentarily missing (peer replaced the file) records the loaded digest (`bytes` of the live file, 0 when it is gone) instead of throwing stale/vanished; cancellation still propagates;
- an unpinned process is unchanged: stale load is refused, vanished/edited Sources abort, the exact bytes are rechecked.
The recorded input names the loaded digest, so the run uses the loaded (snapshot-time) bytes and the edit reaches the next run only.

## Tests
`⚙️configuration/🧪️tests/👁️profile-recheck/🔣️.json` (language-agnostic, schema `🧬️.json` gained edit `vanished`) and `🟦️.ts`: pinned artifact and descriptor producers accept edit after, edit before and vanished (inputs carry the loaded digest, recheck passes); unpinned still refuses edit after, vanished and stale load. Result with the bundled bun: 13 pass, 0 fail.

## Audit of the same class (implementation/policy Sources read live in a pinned run)
- Already pinned-safe (skip self-check when `implementationPinnedV1()`): revision reader, store, descriptor, receipt, graph closures, observation, inventory, build-graph consumer.
- Fixed here: Cargo profile policy recheck (the only recheck of a loaded implementation Source that ignored the pin for non-descriptor producers).
- Intentionally kept, retried not fatal: nx authorizer bundle publication (`🛠️tools/🟦️.ts`, content-addressed, `retryOnConcurrentEditV1("read"|"build")`), preparation recipe custody (see `🔎️preparation-custody-churn.md`, retried per recipe).
- Intentionally kept, they are project inputs not implementation: Cargo workspace/unit Sources, `Cargo.lock`, compiler source witnesses. Under `digest` mode these are live by design; immunity needs `run` in `root` mode (not done).
