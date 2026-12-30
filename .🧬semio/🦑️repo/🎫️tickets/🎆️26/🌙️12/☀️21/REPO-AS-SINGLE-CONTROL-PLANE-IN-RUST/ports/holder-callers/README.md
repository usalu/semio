# Holder callers: the TypeScript readers of open files ask the census

Check: `sh apply.sh`. Write: `sh apply.sh --apply`. Order: `mesh-unread-43`, sync-ready's r5-6 (index lock, replica, git daemons), this patch and `../holder-callers-rust`, then `../holder-callers-law` last.

## What changes

Lane busy test, capture and runner holds (`cacheOpenCoveredV1`; Windows answers by the rename question), fleet-collect image holders and retired cache images (new reason `retired-image-unknown`, en and de), ticket-output openers, lease holders, snapshot lanes, fleet activity, port listener, compiler descriptor captures, machine-state directory repair, slice lab, hub bootstrap. A census that cannot answer keeps the file.

Also: names with bytes outside ASCII arrive escaped from `lsof`; directory repair and slice lab compared them unread (`holderNameV1`).

## After sync-ready's reading

- Directory repair on Linux reads `/proc` through `readProcPathsV1`; an unreadable process of this user gives `null`, nothing moves. Processes of other users are left out, and the repair says so in en and de: free only as far as this user can see. Its macOS listing waits 60 s, not 120 (it holds the repair lock).
- Fleet activity: `partial` when any asked process is missing from the answer (`answeredEveryV1`).
- Windows rename question: a `<name>.probe-<pid>` left by a stopped process gets its name back before the next question in that folder and before captures are listed (`recoverAskedRenamesV1`, tested by stopping in between). If the name was taken again meanwhile, the old folder stays aside and is not deleted. Opening with an exclusive share mode is not used: it needs FFI and says nothing about files opened inside a folder.
- The runner was missing from the first cut; it is in now, rebased on today's live file.
- Shared cases `🧹️cache-gc/🧪️tests/👁️open-covers` for TypeScript and Rust.

## Checked

Sandboxed runs in a copy: all 59 cache-gc test files; 4 are red and fail by the same names on unchanged sources. Repair, lane busy, open-covers and activity tests green. `reverts-live.py`: clean.

Not run: type check (through `repo capacity run`; file list in `files.list`). The Windows branches were not run on Windows.

## Open

- Reporting-only readers.
- Windows `mountvol` recording.
- `realRelinkPortsV1` (cache-gc relink) lists no holders unless `lsof` is injected, and nothing injects it outside tests; it has no production caller.

## Recut on live (a751)

One import line in `🧹️cleanup/🎛️command/🟦️.ts` moved; nothing else changed. `reverts-live.py` clean, `apply.sh` checks
and refuses to create over an existing file.

Tests green on the tree copy: repair 8/8, lane busy 8/8, pruning budget 12/12, activity 6/6, cache gc 34/34, cleanup
command 14/14, torn 1/1, funded retirement 2/2, raw spawn law 10/10; on a fresh clone of live with this patch:
`accepted-census` 5/5, `💾️cache/🧪️tests` 47/47, `👁️open-covers` 1/1. Two expectations of the patch's own tests were stale
against the census (`-nP` is now `-n`,`-P`; the program comes from the census) and are fixed.

Note for the type check: `🛰️sidecar/activity.test.ts` uses `expect` in a `node:test` file (TS2304); it passes under bun.
