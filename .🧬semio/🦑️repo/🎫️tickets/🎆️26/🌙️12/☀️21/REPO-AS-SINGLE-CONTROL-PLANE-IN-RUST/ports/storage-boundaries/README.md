# storage-boundaries (NOT VERIFIED YET: do not apply before "verified" is written here)

See `T/storage-backend-boundaries.md`. Moves files, so it deletes old paths: second reading by sync-ready.
`sh apply.sh` checks, `sh apply.sh --apply` applies. After `cache-retirement-tests`, `fixed-host-port`, `step-f`,
`step-f2`, `clone-copy`. Any change to a touched file since the cut makes `apply.sh` refuse; then I cut again.

So far: backend laws 6/7 (the seventh is `sealing-leftover`), run before the last edit of the mounted-receiver port.
Commitment 11/11, funded receipt 3/3, roster 33/33, receipt interleaving 5/5, host commitment 7/7, platform contract 6/6,
recovered reader 4/4. Red and not yet compared with the state before the patch: host abandoned 3, host ledger 2, host fit 2,
mount inspection 2, identity 1 (test port fixed since, not rerun), directory 1. Names check not run.
