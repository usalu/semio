# Readiness regressions (01:51 CET `why-not-ready`)

## 1. `undefined is not an object (evaluating 'request.kind')` (67f2f3bb): g1-m03, g1-m07, g1-m15

Stack on the workers: `builtArtifactsInputsV1` <- `greenPayloadPresentV1` <- `adoptGreenRepoReleaseV1` (`💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`).

Root cause: a half-finished refactor of the Green generation. `greenSelectV1` was changed to return `order` as payload identities (`greenPayloadIdentityV1`: binary, release and dispatcher), but `adoptGreenRepoReleaseV1` still looked the receipt up by `row.binary.sha256===digest`. The lookup returned `undefined`, which went into `greenPayloadPresentV1(receipt)` and then `builtArtifactsInputsV1(undefined)`. Another agent had already changed the lookup to `greenPayloadIdentityV1(row)===digest` in the live tree at 01:48; the workers had not yet promoted that. The rest of the refactor was still open, and 4 of the 14 tests of `🟢️green/🧪️tests/🟦️.ts` failed (they already expected the finished behaviour):

- `greenInstalledV1` did not return the `release` of the installed pair and the adoption never passed `installedRelease` to the selection: now both do.
- An adopted generation left no contract record for its binary (`recordedGreenContractsV1` was `undefined`, so a following publication was refused). Now `writeGreenContractsRecordV1` writes it from the signed receipt before the output is placed (a write failure rejects the payload and leaves the output untouched), and it also repairs a missing record of an already present payload.
- The adoption restored and placed only binary and release, while the payload record is keyed by all attested members: a receipt with a dispatcher was "payload not restorable". Now restore, digest check, placement and the "already here" check use `greenPayloadArtifactsV1(receipt)`, and the dispatcher stays executable.

Regression tests: the existing four tests above, plus the dispatcher test now prints the adoption lines on failure. `repo test-file ...green/🧪️tests/🟦️.ts`: 14 pass, 0 fail (before: 10 pass, 4 fail).

Also noted: `🟢️green/prev-green.ts` and `🧪️tests/prev-green.test.ts` are stale copies from Dec 14 that nothing references; they should be deleted by their owner.

## 2. `Original underlying placeholder directory required` (4bdcfd6b): g1-m10, g1-m11, g1-m13

Root cause: `observeNativeDirectoryStateV1` (`native-build/💾️storage/📁️directory/🟦️.ts`) refuses when neither `m` nor `v` is the placeholder (dev, ino) the anchor names (directories replaced after the anchor was written). Nothing reconciled it, so the partition was refused on every start.

State at my first read: another agent was already editing exactly this at 02:03 (`nativeDirectoryPlaceholderLostV1`, the `placeholder:"original"|"lost"` fact and the `rebirth` verdict in `🧱️fixed/🌱️birth/🟦️.ts`, schema and corpus rows `🩺️self-heal/🔣️.json`). I did not duplicate it. I ran `🧱️fixed/🧪️tests/🩺️self-heal/🟦️.ts`: 4 pass, 0 fail (the corpus holds the `lost` rows with a SQLite oracle). The directory test `📁️directory/🧪️tests/🟦️.ts` was started afterwards and had not reported when I stopped.

## 3. `could not compile semio-framework-repo-prelaunch (lib)`: g1-m16

Not reproduced, not fixed. The crate source is unchanged since Dec 17 00:47 and compiled on this machine in runs of Dec 17 21:36 and 22:25. The m16 error is not in its readiness logs any more (stage moved on). The only record is a `compile-health.json` job blocked by `stale-binary-contract`. Most likely a partially replicated tree on m16 at the time.

I could not run a fresh check here: `repo cargo ... check -p semio-framework-repo-prelaunch --lib` (CLI and MCP) panics in the installed repo at `🍎️mounted/🦀️.rs:16` (`inventory time bound`). The installed binary embeds `🧹️cleanup/🎛️command/🧬️schema/🔣️.json` from before another agent added `maximumInventoryMilliseconds` (01:59). The source is consistent now; the binary needs `repo run repo-mcp:install`. I started it, it waited 1100 s behind another install and I cancelled it. The prelaunch check should be rerun after the next install.

## g1-m02

`Case-sensitive host filesystem required for a directory partition (21d6df69)` belongs to the other agent (`install-case-sensitive-partition.md`). Not touched.

## Per-worker result (`why-not-ready` at 02:29)

| worker | before | now |
|---|---|---|
| g1-m03 | dependencies 3/5, request.kind | past it: held by the memory guard, `Built generations required before publication (488adfe6)` (new, not analysed) |
| g1-m07 | native 1/5, request.kind | still request.kind: has not promoted the 01:48 fix yet |
| g1-m15 | native, request.kind | past it: `Node.js provisioning failed` (m12 TMPDIR repair travels by replication) |
| g1-m10 | placeholder | no error; readiness record expired, unverified |
| g1-m11 | placeholder | now `refused by the launcher check (stage-failed)` |
| g1-m13 | placeholder | past it: `Node.js provisioning failed` |
| g1-m16 | prelaunch | past it: promotion exceeded its memory reservation (covered in `worker-native-stage-blockers.md`) |
| g1-m02 | case-sensitive | worker-status 3/6, same error (other agent) |

Delivery: the fixes in the worktree reach workers by replication and their own promotion; I did not seal or `adopt` anything (the `adopt` gate carries the replica module, not this code). m07 and m11 need another promotion round, then a fresh `why-not-ready`.
