# 🧹️ /private/tmp cleaner and what the landing needs (geometry, 2026-12-25 ~02:00)

## Cause
`com.apple.tmp_cleaner` (`/usr/libexec/tmp_cleaner`) deletes files under `/tmp` whose access, modification and change times are all older than 3 days. Ran 00:33.

## Found and restored (from live, only originals unchanged since the tree was made, nothing overwritten)
- `l2n`: the known files plus `shim.mjs`. 491 other live files absent from l2n are not in l2 either: l2n never had them.
- `lv`: ~16,800 files restored; 104 not restored in the first pass because live had changed (they are still absent).

## Protected
`touch -a` on every file of `l2n`, `lv`, `l2` (~01:45). Safe until the night run of 2026-12-28; repeat before then. `p6/app` and `diagnose-x` belong to other sessions.

## Landing inputs in the ticket
- `l2n-whole-against-live-2026-12-25.patch` (3.8 MB, 774 rows, 8 binary) and `.base.json` (per row: live hash it was made against, result hash). Verified: applied to copies of live it reproduces l2n byte for byte.
- `landing-l2n-2026-12-24.manifest.json`, the freeze and landing scripts.
- Limit: the patch applies cleanly while a live file still matches its recorded base. Where live moved (5 rows already during generation), a three-way merge needs that base; only the Git HEAD version or the patch context is left. The merge tool `landing-l2n-merged` still reads `/private/tmp/l2n`.
- `Cargo.lock` files are regenerated, not copied.
