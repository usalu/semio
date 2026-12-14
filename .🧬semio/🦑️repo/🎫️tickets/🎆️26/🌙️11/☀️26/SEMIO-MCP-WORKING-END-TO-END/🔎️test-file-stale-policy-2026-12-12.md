# test-file refused a valid policy: stale copy in the source snapshot

## Symptom
`repo test-file <compile-health environment test>` exited 2 with "The test-file policy ... of this checkout is not valid: /pool is required", although the live policy holds `pool` (edited 17:29) and validates.

## Which copy was read
The persistent source snapshot lane `~/.lv/o/3f08/s/repo` (snapshot sha256:6a734dbd7019, generation 544, path `<lane>/.../🔬️test-file/🔣️.json`, mtime 15:35, no `pool`). Its schema copy was current (copied 17:20, requires `pool`). `readCheckoutTestFilePolicyV1(root)` reads both from the snapshot root, so the old policy was judged by the new schema.

## Why it was stale
- The snapshot advance is journal-driven: only paths named by the replica journal or by the caller (`extraPaths`) are re-verified; a full listing happens only every `fullVerifySeconds` (1800 s; last full verify 17:20:10).
- This machine's own journal (`/Volumes/semio-store/v1/origins/g1-m14/segments/000000000121.jsonl`) has no event after 17:20:52, so the 17:29 policy edit (and the Cargo.lock edit of 17:36) were not yet published. The schema edit (15:40) had been journaled, the policy edit had not.
- The door names only what it derives from the arguments (`snapshotScopeOfOperationV1` in `📸️snapshot/🧊️frozen/📋️used/🟦️.ts`): the test file, its import closure, member directory, vitest configs. The tool's own policy and schema, which `test-file` reads from the snapshot at run time, were not named, so nothing forced a re-check of them.
- The "Could not attach the fixed image g/l/n/o/p/r/t: the mount directory holds files" lines are a red herring: those images are already mounted (`mount` lists `/dev/disk7s1 ... .cache/b/g/m` etc.); the attacher deliberately leaves attached images alone and only reports it.
- The pinned tool tree (a2c278a0a874) is not involved; it is code only.

## Fix (source, with test)
- New leaf `🔬️test-file/📍️tool-files/🟦️.ts` holds `TEST_FILE_TOOL_FILES_V1` (moved out of `🔬️test-file/🟦️.ts`, which re-exports it, so all importers are unchanged and the used-scope module does not load the whole test-file module).
- `snapshotScopeOfOperationV1` now adds the policy and schema to the used files of `test-file` and `test`; they become `extraPaths`, which the advance re-verifies against the live tree every run regardless of the journal.
- Test added in `📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts` (policy and schema named for `test-file` and `test`, not for `typecheck`); 5 pass.

No cache was deleted; the lane healed itself via the normal advance (new snapshot sha256:46a583addf4a).

## Result
`repo test-file ".../🏥️compile-health/🧪️tests/🏠️environment/🟦️.ts"` passes (3 pass, exit 0).

## Residual
The local replica journal not publishing since 17:20 is a separate issue (daemon/sweep), not investigated. Other commands that read tool policies from the snapshot root (typecheck, land gates) have the same exposure for their own files.
