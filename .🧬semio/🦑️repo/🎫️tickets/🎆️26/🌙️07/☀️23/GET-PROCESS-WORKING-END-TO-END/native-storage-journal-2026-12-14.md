# Native storage journal refused by its schema (2026-12-14)

## Symptom

Native builds of `repo ./📜️script.ts dev playground process3d react prototype` close process admission with
`Native storage journal .cache/b/n/m/storage-events.jsonl unreadable: Native storage journal line 4 refused: Invalid native storage Event: ... must match exactly one oneOf branch`.

## Root cause

- The journal (218 lines, last written 2026-12-10 04:18) is stale data of an earlier design: 44 `namespace-created` events of owner `repository:nx-namespace`, kind `compiler-state`, each with a nested namespace directory. The native storage schema (`💾️storage/🧬️schema/🔣️.json`, `Event`) dropped that event when children became siblings; `nativeStorageEventV1` refuses it (also pinned by `💾️cache/🧹️retirement/🧪️tests`: "refuses namespace receipt and event DATA").
- No writer emits it any more. A grep over all sources finds `namespace-created` only in test data: the stale corpus, a dead relocation test and the retirement refusal test. The nx graph writer and the custody `worker.rs` do not reference it.
- The store already retired such a generation (`💾️storage/🩹️stale`, used by `readHealedCleanupJournalV1` and `read`), but (a) the planner resolved the relative directories of the journal against the process working directory, so every real journal planned zero namespace directories (the corpus used absolute directories only), (b) the observer paths (`readOnce`, protected-parent and cleanup reads) are read-only by design and refuse, and (c) nothing told a human what to run: `repo doctor` reported `ok`.
- Device identity: the journal records `parentIdentity` `[16777229,160885741,1017159680,16777263]` (image dev, inode, size, mount dev). The `n` image was remounted and now mounts as dev 16777259, so even a schema-valid journal would keep children whose recorded parent identity no longer matches; the same re-baseline resolves it.

## Changes

- `💾️storage/🩹️stale/🟦️.ts`: relative journal directories are resolved against the storage root (real bug, the live journal is relative).
- `💾️storage/🟦️.ts`: the unreadable-journal message names the repair `repo doctor --fix --only=storage`.
- `💾️storage/🩹️stale/🧪️tests/🔣️.json`: the corpus is now realistic (full child objects, relative and absolute directories) and states per case the refused line and event, the mount device, `deviceStale`, `retirable` and the targets; new cases: accepted journal, remounted device, retired generations, persistent state.
- `💾️storage/🩹️stale/🧪️tests/🟦️.ts`: the real projection must refuse exactly the declared line of every case.
- Removed `💾️storage/🧪️tests/🚚️journal-relocation` (test of an API that no longer exists, fixture with the dropped event).
- Doctor: `🩺️doctor/🔎️probes/💾️storage/📜️journal/🦀️.rs` (new probe, validates every line against the `Event` of the storage schema, finds stale mount devices, plans the generation), facts `storage.journals` (schema + TS type), rules `storage.native-journal-refused` (error) and `storage.native-journal-device-stale` (warn), safe repair `storage-native-journal` (probes `🦀️.rs`, policy), analysis, two fixture cases with oracle rows. The shared corpus is the language-agnostic test: TypeScript checks it against the real projection, Rust (`📜️journal/🧪️tests/🦀️.rs`) against the doctor probe.

## Repair safety

Only a mounted cache partition; only entries below the mount point that the journal itself names; never a journal with live `persistent-state` or non-JSON lines; skipped while a lease holder or waiter on `native-storage:*` or the image exists; images below the entries detach without force.

## Also changed (coordinator request)

- `🗂️workspaces/🦀️cargo/🩺️diagnostic/🟦️.ts` `preparationFailureTextV1` and its use in `🟦️.ts`: a failed preparation child (`synchronize`) no longer reports only its structured progress records (`{"owner":...,"stage":"loading"}`); progress lines are dropped, both streams are searched. Test in `🧪️tests/🎛️preparation/diagnostic.test.ts` (passes).

## Verification status

- Passed: stale-journal TS test (5 tests, incl. relative directories and the real projection refusing exactly the corpus lines), doctor oracle test (8 tests, two new cases), diagnostic test.
- Doctor probe test `journal_tests` (cli crate): code compiles; first run found two test/schema bugs that are fixed (cross-document refs in the full schema, `refusal` read); the rerun could not finish because the shared rust image (`.cache/b/r/m`) kept hitting 100% from other agents and the machine capacity queue was saturated.
- NOT yet done: `repo run repo-mcp:install`, `repo doctor --fix --only=storage` on the live machine, and the dev-command verification. A detached `repo capacity run --memory=3072 -- repo ./📜️script.ts dev playground process3d react prototype` (log `🗑️generated/nsj-dev.log`, 25 min limit) waits for capacity; the first native transaction heals the live journal through the fixed TS planner. Check `.cache/b/n/m/storage-events.jsonl` mtime (still 2026-12-10 04:18 when this was written).
