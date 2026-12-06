# Bless Write-Back From the Frozen Snapshot Lane (2026-12-05)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot`.

## Defect

`repo cargo`, `repo test-file`, `repo test` and `repo typecheck` run the command in a child whose checkout is a frozen lane of the source snapshot. A golden regeneration run (`SEMIO_UPDATE_GOLDEN=1`, e.g. EN 1992 `regen_dsl_and_pack_assets_match_the_codecs_or_bless`) rewrites the checked-in assets inside the lane. Only the lock files of `ownWrites` (Cargo.lock, bun.lock) and the declared `outputs` of a `repo run` task were ever published; the rewritten assets stayed in the lane and were discarded, so developers copied them back with temporary dump tests.

## Root fix

After a successful run (exit code 0) that is a declared bless run, `snapshotRunV1` publishes the source files the child rewrote back to the live tree.

- Switch (schema-first): `🔣️.json` `bless.environment` (closed by `🧬️schema/🔣️.json`): `SEMIO_UPDATE_GOLDEN`, `SEMIO_UPDATE_OUTPUT_STAMPS`, `SEMIO_FIXTURE_REGENERATE`, `SEMIO_REGENERATE_NOTE_DIFF_FIXTURES`, `SEMIO_ENERGY_BESTEST_REGENERATE`, `SEMIO_ENERGY_EPJSON_REGENERATE`, `SEMIO_VDI_REGEN`, `SEMIO_VDI_REGEN_FIXTURES` (every variable already used by a Rust or TypeScript test helper in the repo). A run is a bless run when one of them is set to a value that is not in `bless.disabled` (`""`, `0`, `false`, `off`, `no`). Further bounds: `slackMilliseconds`, `maximumFiles`, `maximumBytes`, `examples`.
- Candidates (`🥂️bless/🟦️.ts` `blessChangedV1`): the regular files of the lane's source closure (the same enumeration the snapshot captures, so excluded folders, heavy linked members and links never enter) whose modification time is not older than the command start minus the slack. The lock files of `ownWrites` are left to their own write-back.
- Decision per file (`blessDecisionV1`): `refused` (path unsafe), `same` (live file already holds the new bytes: skipped), `conflict` (the live file's identity differs from the identity recorded at capture, it vanished, or it appeared although the capture had none: not overwritten), otherwise `publish`.
- Path safety (`blessPathSafeV1` plus a physical check): no empty, dot or dotdot segment, no backslash, drive letter or absolute form, the first folder must be a declared source root (`roots` of the effective policy plus `rustRoots`; a file of the checkout root is allowed), no symbolic link in the live or lane path or as the leaf, regular file within `maximumBytes`.
- Publication (`blessPublishV1`): hidden file beside the target, identity of the live file re-checked just before the rename, atomic rename. Every published lane copy is put back to the frozen content (the old live file, removal for a new file), so the lane still equals its digest and the judge counts the write as the command's own (the written hash goes into the adopted map of `snapshotJudgeV1`).
- Reporting (en and de, `📖️texts/🔣️.json` `bless.*`): the list of published files, conflicts and refusals are printed on stderr. A conflict, a refusal or a failure makes the command exit 1 (the requested bless did not reach the live tree); the live files are never overwritten in those cases. Deletions never reach the live tree.
- Wiring: `🟦️.ts` `snapshotRunV1`, after the lock-file adoption, not for isolated runs.

## Tests (language-agnostic)

`🥂️bless/🧪️tests/🔣️.json` is the fixture (16 path cases and 7 switch rows: modified file with emoji and accent folders, root file, new file, unchanged, already published, live edited, live deleted, live appeared, outside roots, dotdot, leading dotdot, absolute, drive, backslash, empty segment). `🐍️.py` is an independent Python implementation (hashlib, plain string logic) of the decision and the switch table. `🟦️.ts` checks: decision table equals expectation and the Python oracle; published bytes equal, others untouched, nothing escapes, no stray hidden files; lane copies put back; symlinked live folder and leaf refused; byte bound; write-back selects only files written since start and skips lock files and links; file-count bound publishes nothing; policy schema closed.

## Result

- `🥂️bless/🧪️tests/🟦️.ts` with the pinned bun: 9 pass, 0 fail (49 expectations, Python oracle agrees). `repo test-file` for the same file was starved by the host capacity queue and a content-store 503, so it was verified with the pinned bun directly.
- `🧊️frozen/🧪️tests/🟦️.ts` (policy and schema users): 27 pass, 1 fail; the failure is a 5 s timeout of the typecheck-file-list test while `exec` waited in the capacity queue (host load 14), not related to this change.
- `repo --help` works.
- Not exercised end to end: a real `repo cargo` bless run on the EN 1992 test (the unit tests cover the write-back, the `snapshotRunV1` wiring is untested).

## Command

`SEMIO_UPDATE_GOLDEN=1 repo cargo test <the usual EN 1992 arguments> regen_dsl_and_pack_assets_match_the_codecs_or_bless`; the stderr names the published files; commit nothing, review `git diff` of the assets.
