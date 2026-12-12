# Result SNP (12/11 ~21:20): `repo test-file A B` pool still failed in snapshot mode

## Verdict
Not (a), but (b): the lane is NOT stale. At 21:11 the lane `repo-6` and the sealed implementation (`.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/e5971260...json`, promoted 21:03, base64 file entries) both held the byte-identical TFX version of `🧵️pool/🏃️run/🟦️.ts` (sha256 9fd5b0a8...). The new setup-fault fallback ran (notice present), so the new code did run. The roots fix was incomplete.

## Cause
TFX derived the child roots from the pool process `process.env`. At run time that env is NOT the exec env: `withRepositoryCommandEnvironmentV1` (`⌨️command/📥️context/🟦️.ts`) patches `SEMIO_WORKSPACE_ROOT` to the command root, which is the live checkout (the door root comes from the sealed implementation, `root` = live), while `REPO_ROOT` stays the lane. Proven with `ps eww`/`lsof` on a real pool: parent cwd + exec env = lane, child cwd = lane, child `SEMIO_WORKSPACE_ROOT` = live, `REPO_ROOT` = lane (the mixed pair). The child then resolves its file against cwd = lane while its resolution root/bases are live only: "File is outside the checkout" again. Direct launch of `repo test-file --json -- <file>` in the lane with both roots = lane keeps them (verified with `ps eww`), so the fix is to hand the child the true lane.

## Done
- `📸️snapshot/🧷️origin/🟨️.mjs` (+ `🟨️.d.mts`): new `snapshotRootOfEnvironmentV1(environment)`: the snapshot root named by the receipt (`SEMIO_SOURCE_SNAPSHOT_RECEIPT`), validated through `snapshotOriginOfRootV1`; nothing outside a snapshot.
- `🔬️test-file/🧵️pool/🏃️run/🟦️.ts`: child roots (`SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`) = that lane root when the process stands in a snapshot, none otherwise (never the possibly rewritten env variables). Docstrings updated.
- Tests: origin `🧪️tests/🟦️.ts` (receipt names the lane, ignores the workspace variable, missing/relative receipt -> nothing; 15 pass); pool test `child runs stand where this process stands` rewritten with a real receipt (lane roots win over a live-pointing own env and localized env; no receipt -> env untouched; 17 pass incl. the real-process two-file test).

## Verified-by
- `SEMIO_SOURCE_SNAPSHOT_MODE=off repo test-file` on both test files: origin 15 pass, pool 17 pass.
- Snapshot-mode repro at 21:25 still shows the old pool behaviour (child fails, serial fallback passes both files, 36 s): the sealed implementation `5857faf1` (promoted ~21:22) still holds the TFX file (sha 9fd5b0a8), live is now 2aa8f862. The implementation promotes in the background after a live-tree change (`[implementation] ... promotion runs in the background` notice), minutes later; FRESH=1 only refreshes the lane, not the sealed implementation.

## Not done
- Snapshot-mode confirmation of `[test-file] 1/2 ... passed` from the pool if the promotion had not landed when I stopped; re-run the repro after the implementation promotion (`implementation/<id>/current.json` digest changes, `[implementation] ... promotion` notice).

## INSTALL REQUEST (SNP)
None: bun/TS door, sealed implementation promotes itself.
