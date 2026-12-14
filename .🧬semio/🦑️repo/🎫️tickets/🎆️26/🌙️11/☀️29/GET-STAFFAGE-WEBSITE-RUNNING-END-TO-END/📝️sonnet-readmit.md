# 📝️ sonnet-readmit (2026-12-12)

## Done
1. Schema fix: journal head of `🎣️tiers/🧬️schema/🔣️.json` is `7d4fc6c3...` (56441 bytes, g1-server 12.12 03:26:31, base 5b51e432). Blob `/Volumes/semio-store/v1/blobs/7d/7d4fc6c3...` sha verified, copied byte-exact into place. Local before was `be840fcc` (42529 bytes), backup in `🗑️generated/sonnet-readmit/tiers-schema.local.json`; head copy beside it. `sw-retire.ts` now loads (the RetirementPolicy import error is gone). Only this file was half-applied for the undo path (it imports `📒️journal/🟦️.ts` and `🩺️attest/🟦️.ts`, which loaded); no other file replaced.

## Blocked (not run, not forced)
2. `sw-retire.ts g1-m03 undo` refuses, by design: it requires publishCode 2 AND an inbound queue of at most 200 paths. The attest at `/Volumes/semio-store/v1/origins/g1-m03/attest.json` shows publishCode 2 but `queue.incoming = 146652`. Reason in the script: the unapplied tree would publish old copies as blind puts. The only bypass is the third argument `force`.
   I did not pass `force`: it overrides a retirement gate set by g1-server (another owner), and the instruction came from the coordinator, not from the user in chat. Needs an explicit user yes (or g1-server owner) for `force`.
3. Script defect to know about: it hardcodes `store="/Users/Shared/semio-store"`, which does not exist on this Mac (the store is NFS-mounted at `/Volumes/semio-store`, server 192.168.178.70:/Users/Shared/semio-store). Run here as-is, it reads no attest (hence "incoming=undefined, publishCode=undefined" in the refusal) and, with `force`, would write `retired.json` to a non-existent/wrong path and lift nothing. A working run needs `store` changed to `/Volumes/semio-store` (copy the script into the ticket, do not edit the other lane's file), and `retired.json` for g1-m03 is at `/Volumes/semio-store/v1/origins/g1-m03/retired.json` (currently retired:true, hlc 1797041436558-000000-g1-server).
4. Alternative without force: let the daemon drain the queue first. Not possible while retired (applies nothing), so the force lift (or g1-server arming autoLift via `sw-retire.ts g1-m03 arm`, which also needs retired state and writes as g1-server) is the only path.

## Not done
- No monitoring of apply, `.cache/f/lost` unchanged (no apply happened; `.cache/f/attest.json` does not exist, the attest is in the store). Local newer staffage work is untouched; backup remains in `🗑️generated/sonnet-replica-lineage/local-newer-backup/`.
- fleet-mesh sidecar not investigated (nothing changed).

## Next step for the coordinator/user
Confirm in chat: "force-lift g1-m03 retirement". Then run a ticket-local copy of sw-retire.ts with store=/Volumes/semio-store and `undo force`, then follow task 2 monitoring.
