# AUT2 (wave 12/13 morning): graph-refresh performance landing

## Done (live since 07:2x-08:0x, after FLIGHT 69 VIEW READY)
- set-directory-index.patch applied (11 files; 9 new under owner-discovery/directory-index).
- set-owner-records.patch applied (about 55 files; list in 🗑️generated/aut2/files.txt, same as the INSTALL REQUEST list).
- Test fixes beyond the patches (live):
  - members/tests/child: node `--experimental-transform-types --no-warnings` for both spawns (strip-only TS refusal, AUT-19 cause).
  - inputs/storage/tests/ledger: record stems `<24>-<12>` (patch-caused), `pins` with `graceGroups` (stale before the patch).
  - headroom/closures/tests/groups: scenario member-indexed-pack uses the shared `inference/np` layout; the 13 extra stem characters pushed the selection layout past the 256-character materialized-path limit (patch-caused; limit not raised).

## Verified by (repo test-file, live)
- Pass: indexed-manifests, directory-index (7), shared holder (3), owner-records (3), native-scope, closure-repair, lru, scan, members, resolve, supersede, in-flight-temporary, row-log-spill, fleet-marker, project-farm suites (hub, warm-jobs, root, relieve, registry, declined), present, owner-key-text, ledger (after fix), child (after fix), groups (after fix, 598 s).
- Red, not patch-related: headroom/tests/🟦️.ts (254 s): `queued-cancel` custody and Nx pressure recovery; errors are "did not end with its declared primary rejection" and "test reached the live repository store of the checkout" (assertion/guard, not a timeout). The patch changes only the `optional-queued` path in that file.
- Baseline overlay (reverse-applied clone under 🗑️generated/aut2/base) could not run suites (no .git, source revision refused); causes were settled by reading the failures.

## Not done
- Before/after refresh timing (measure-second-selection.sh not run; baseline `repo show projects` 2.0 s reads the sealed graph, no refresh).
- optional-cache suite and observation/storage directory suites not run per file (directories are not accepted by test-file); alternating-selections and restart-reuse not run live.
- Scanner cure for the closure parse (item 3): not implemented; the cause of the 1,350 double parses is unverified and the rewrite needs a parity proof.
- Rollback aid: scratchpad/aut/rollback-sets.sh; scratch overlay 🗑️generated/aut2/base (3.5 GB clone, delete when done).
