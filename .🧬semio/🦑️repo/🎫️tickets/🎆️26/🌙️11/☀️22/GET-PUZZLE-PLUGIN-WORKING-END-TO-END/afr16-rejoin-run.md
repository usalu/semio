# afr16 - rejoin run of g1-m04 (steps 0 to 3 done, stopped at step 3)

Date 2026-12-15. Plan: afr15-rejoin-plan.md. Nothing was published, no service was touched, no ticket tool used.

## Step 0
asy14-apply3.py (pid 3730956) exited on its own at about 02:20 (bounded check on /proc, no pgrep).

## Step 1 (off-tree backups in /home/deck)
- afr15-local-backup-2026-12-15.tar (2.4 GB, 27630 files): every file of `git ls-files -m -o --exclude-standard` with mtime after 2026-12-14 12:00. The plan's xargs/find pipeline produced an empty tar (10 KB), so the list was filtered with a short python script instead.
- afr15-cache-f-2026-12-15.tar (0.96 GB): `.cache/f/lost`, `.cache/f/conflicts.json`, `🗑️generated/afr14-preimages`, `🗑️generated/asy14-preimages`.

## Step 2 (narrowed to the module shared-worktree)
Script: afr16-module-sync.py (fleet content = newest snapshot 1797247745413-000000-g1-server plus later journal, as afr14-compare.py computes it).
- 111 files differed, 25 were missing, 10 were deleted in the fleet but present locally. After apply: 0 / 0 / 0, no local-only files.
- For every differing or removed file `diff -u fleet local` is in afr16-local-patches/<path>.patch (121 patches); the 10 removed files are also copied under 🗑️generated/afr16-removed/.
- Intentional fix work: the differing module files are all hand-merge results of afr14 (mtime 2026-12-14 18:32 to 19:26) or stale pre-outage copies (Dec 1 to 8). The remote-cache, disk admission and host-capacity work lives outside shared-worktree and was not touched.

## Step 3 (digest) - DOES NOT MATCH, stopped
- Local `codeDigestV1`: 4c6623ff... ; g1-server attest `code`: ba8ec521db50c5808e8c6390263910db2f10cb88b7b226eb48aa620ee9bc53bf.
- Cause: the digest is not only over the module. Its import closure has 3744 files, of which 3605 lie outside shared-worktree (`../../../..`). All 211 differing files are outside the module (the module part is byte-identical to the fleet): see afr16-digest-diff.txt.
  - 191 differ from fleet content, 9 are not held by the fleet (local only), 2 are deleted in the fleet but still imported.
  - By area: 118+4+2 under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` (caching, storage, cas/volume sizing, build), 42 under `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build` (admission, storage), 16 under `🏃️process/🏗️build/🌡️host-capacity`, plus single files in metrics, checkout-snapshot, owned-execution capture, sandbox, packages/typescript, wasm-build, ui react target, plugin, filesystem store-gate, manifest/actor generated.
- Per the task rule these are live agent work, so they were not changed. Steps 4 and 5 were not run because the digest cannot match. g1-m04 still attests 399a58a2.

## What is needed
Either (a) accept setting those 211 outside files to fleet content (their local versions are then saved as patches first), or (b) have the fleet code digest be the module-only one. Then re-run step 3, 4, 5.

## For a human on g1-server, only after step 5 holds
`repo replica retire g1-m04 --undo`
