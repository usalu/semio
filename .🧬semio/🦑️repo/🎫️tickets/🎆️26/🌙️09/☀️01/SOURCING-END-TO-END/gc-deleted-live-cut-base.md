# gc deleted a live cut store (`~/.l/3f08/c/...`) on 2026-12-09

## Findings (evidence)
- Only candidate: the disk-watermark `repo cache gc --reclaim=...` -> area `land-overlays` (root `{home}/.l`; `land-overlays-cas` root `{home}/.cache/semio/cas/l` runs the same code). The volume root `~/.lv/o` is not swept by any gc path (grep: no collector names it); fleet-collect `overlays` only touches names matching the remote-clean pattern (not `c`).
- `realDiskWritersV1` case `land-overlays` (disk-recovery/real) treated EVERY child directory of `~/.l` as an overlay base and then:
  1. `.snapshot-leases` (the lane lease databases) was swept as a "base": its `*.sqlite` files older than 3 days (beyond the newest 2) were removed by `selectExpiredV1`. Evidence: the oldest lease file left is Dec 6 14:30, i.e. just under the 72 h bound.
  2. A real base such as `3f08` with a (stale) `3f08.checkout` record counted as orphaned when `landCheckoutGoneV1` saw a different `dev`. The Dec 7 reboot renumbered st_dev, so a live checkout looked replaced. The orphan path selects ALL entries of the base except `s` (protected by `remoteCleanProtectedNameV1`) and `w-*`; the cut store `c` was not protected, and the only liveness check was `<overlay>.lock`. So `c/<digest>` was `rm -rf`ed under the running rustc (cwd vanished -> ICE), then `rmdir base` + the record removal succeeded (no `s` existed yet; `s` was recreated at 13:16, explaining why the base and `3f08.checkout` are gone now and `s` is fresh).
- No other path removes `~/.l/<hash>/c`: `pruneCheckoutSnapshotsV1`/`retireCheckoutSnapshotInV1` check `liveHoldersV1`.

## Root cause
Sweep ownership error: land-overlays sweep did not restrict itself to overlays, ignored the cut store's holders (`c/.holders/<id>/<pid>`) and lane leases, and used a reboot-unstable identity (`dev`).

## Fix
- `land/checkout`: identity is path + inode only (record `{version,root,ino}`; schema, type, reader/writer, bilingual schema comment updated). A changed device never means "replaced".
- `checkout-snapshot/short-base`: `checkoutShortBaseNameV1` (only `<4 hex>` children are bases, so `.snapshot-leases` etc. are never swept).
- `checkout-snapshot`: `checkoutSnapshotDirectoryNameV1` and `retireIdleCheckoutSnapshotsV1(dir)` (the own prune with exclusive lease + live-holder check, retained 0).
- `disk-recovery/real` land-overlays: only hash-named bases; `c` is excluded from the age/orphan selection; for an orphaned base the idle cuts are retired through `retireIdleCheckoutSnapshotsV1`, then `rmdir` (fails on a non-empty base, so a base with a held cut/lane is never removed). `s` stays protected (own lifecycle).

## gc run records never finalize (second bug)
Cause: `repo` (Rust) execs bun which runs `door/script.ts`; the sealed trampoline then runs the real door in a CHILD (`runSealedDoorV1`, stdio inherited). The child's `finishRunFromEnvironmentV1` requires `record.pid===process.pid`, which only the exec'd trampoline process satisfies, so nobody closed the record, and the child's inherited stdout/stderr bypassed the tee in the parent (empty output.log). Reproduced: `repo cache gc --dry-run --area=run-records` (exit 1) left state "running" and an empty log. Fix: `door/script.ts` registers the finish hook in the owning process; `runSealedDoorV1` pipes the child's stdout/stderr through the parent's (teed) streams when `runOutputOwnedV1(process.stdout)` (new in `run-record/tee`). Not verified live (the live run is pinned to a snapshot of the tool); the 951 stale gc records and others are removed by the existing run-record bound once their pids are gone. Note: this also explains running records of nearly all sealed commands.

## Files changed
- land/checkout: `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, new `🧪️tests/🐍️oracle.py`
- checkout-snapshot: `🟦️.ts`, `🏠️short-base/🟦️.ts`
- disk-recovery/real `🟦️.ts`
- run-record/tee `🟦️.ts`, `🧪️tests/🟦️.ts`
- sealed/trampoline/launch `🟦️.ts`; door `📜️script.ts`

## Tests
New: record identity ignores device (extra `dev` ignored); python oracle agrees on gone-judgment; sweep keeps a held cut, `s`, lane leases, removes idle cuts of an orphaned base and the held cut once released; tee ownership + subprocess test that closes the run with exit code 3 and records output.
Results (`repo test-file`): land/checkout 9 pass; run-record/tee 6 pass; short-base 6 pass; disk-recovery 31 pass; sealed/trampoline 12 pass, 1 fail (`the entry's role, kernel table...` expects the text "Captured door requires its declared role" in `sealed/🚪️entry`, which another change turned into a message id; unrelated to this work).
