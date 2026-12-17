# Dependency store wipe under a live release run — 2026-12-15

## Evidence
- `.cache/b/d` (dependencies image, 29 GB sparse) and `.cache/b/o` (diagnostics image) were born again at 16:03:12 and 16:03:17 CET (`image.json`, `storage-events.jsonl` hold one fresh `reserved`/`committed` pair each). The old `fixed.dmg` and the store inside it (`m/j/412e0d7ffe81bbf15e7a`) are gone; `.cache/b/p`, `r`, `l`, `t` were not touched.
- Unified log: a burst of `hdiutil` detach / `diskarbitrationd` unmount+eject events 16:03:08.2 to 16:03:16.8 (about 6 images), directly after the lane image `p29be7b` was retired (`.cache/b/r/shards.jsonl`, 16:03:07.85) when the release run gave up on it.
- The release run (`.cache/f/runs/20261215T092614941Z-97053-u926h7`) read its dependencies through `~/.lv/o/3f08/s/source-bf30dda1/node_modules -> .cache/b/d/m/j/412e.../node_modules`. Nothing recorded inside the image names that snapshot, and a snapshot link is not a lease.
- Same pattern on 2026-12-13 (`repo-cold-dependency-recovery-2026-12-13.md`: "dependency image eviction actor unproven").
- The actor process itself cannot be proven from the logs left: the warden log has no entry for 15:55 to 16:14, the reclaim log ends 13:58, and the unified log keeps no command lines.

## Findings (code, not conjecture)
1. Image users are only seen when the image is mounted and only as the checkout root link, `j/<20 hex>`, `pointer/*` and `consumer/*` inside `m` (`nativeImageConsumersV1`, `🌐️platform/📋️contract/🟦️.ts`). A retained snapshot root whose `node_modules` points into the image is not a user at all.
2. That consumer check guards `retire-image` (`🧱️fixed`, `🍎️image`) and the `regrow` wrapper, but the single funnel of every whole-image retirement, `resetRepositoryCacheNamespaceV1` (`📥️opening/♻️reset/🟦️.ts`), only looked at the journal verdict (`admitted` / `lane-charges`). The pressured `recovery` branch, `repo cache reset`, cache-gc oversize/over-budget retirement and the relink retire all end there.
3. `regrowElasticImageOutcomeV1` ignored the result of the reset and reported `"retired"` even when nothing was retired.
4. `retireStaleNativeStorageV1` (`💾️storage/🩹️stale`) force-detaches and `rm -rf`s everything below a journal the current schema refuses. It only plans entries below its own journal root (inside one image), so it cannot remove `.cache/b/d` itself, but it is the same kind of unguarded teardown: concurrent schema edits in the shared worktree make every journal "stale". Not changed here; flagged.

## Fix
- New `📥️opening/♻️reset/🔗️users/🟦️.ts`: `dependencyImageUsersV1` = recorded consumers plus the `node_modules` links of every retained snapshot root (`<short parent>/s/*` sealed source snapshots, `<short parent>/c/*` checkout snapshots, plain and overlay parent) that resolve into the image. `dependencyImageUseReasonV1` words the refusal.
- `resetRepositoryCacheNamespaceV1` declines (no retirement, bilingual notice key `used`, `disposition: journal` for recovery) while the image has any user. Applies to every whole-image path, whichever caller.
- `regrowElasticImageOutcomeV1` returns `"skipped"` instead of a false `"retired"`.
- Test: `🔗️users/🧪️tests/🟦️.test.ts` + `🟦️.json` (language-agnostic cases, python3 `os.readlink` oracle).

## Lane image "still attached or held by another process after 120 s"
`waitNativeImageBackingFreeV1` treats an image as held while `hdiutil info` lists it (also a stale attachment of an ended attempt) or another process has the file open, and fails closed on any probe error; it then waited the whole 120 s on every one of the 22+ lane births (`p03cc13` ... `p29be7b`) and the run died with ENOSPC after 1923 s. Fix: a backing held for `backingStaleMilliseconds` (15 s, schema) is offered to a new `release` port, once per window; the probe's `release` politely detaches (never forced, a busy image still refuses) the exact image when the inventory lists it attached. Wired into shard unheld, in-place grow and cleanup create. Tests added to `🍎️image/🔁️detach/🧪️tests/🟦️.ts` (25 pass); grow (10) and shard (33) suites pass.

## Not done / follow-ups
- Heavy suite `♻️reset/🧪️tests/🟦️.ts` cannot run now: checkout `node_modules` is empty after the wipe (`ajv` missing). Re-run after `repo` re-syncs dependencies.
- Unmounted image: consumers inside are invisible; only the root link and snapshot links count. Retirement needs a mounted image under EX custody, so this is covered for whole retirements.
- Consider guarding `retireStaleNativeStorageV1` with the same user check.
