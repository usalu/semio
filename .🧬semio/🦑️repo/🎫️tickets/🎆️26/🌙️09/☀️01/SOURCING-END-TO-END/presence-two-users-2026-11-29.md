# Presence two users (2026-11-29): not completed

Blocked the whole session: a peer's `wasm32-wasip2` cargo build held the build gate (7 processes, 30+ min), so no build of mine started. Nothing was built, run or verified. No en/de result exists.

## Tree state
Everything temporary was reverted: no `[DEBUG]` line remains, `PeerRosterPublication::step` is back to its original body, `🧵️job/⏱️context/🛬️owned/🦀️.rs` is back to its original text. No target dir `/Users/ueli/t/src-presence` was created; no 6083/8789 process was started.
Added scripts: `presence2-run.sh` (cargo with own target dir, -j 2 by caller) and `presence2-gated.sh` (waits for no wasm build and memory >= 30%).

## Roster findings (reading only)
- The fixture caller (`OriginalFixtureCaller::context()`) and production actor contexts (`OriginalActorContext::borrow_context`) both attach an original decoder, so "context has no decoder" is probably not the cause of the earlier unfunded scope.
- The peer's routed attempt (git index) reroutes `step` via `with_native_receiving_work(&mut scope, demand, ..)`, restricts the grant by the issued scope grant and consumes progress through `consume_receiving_retained`. Reapplied, it is the right shape but unverified.
- Next step: run `-p semio-plugin-tests-09-2 peer_` with a `[DEBUG]` print at each `return Ok(false)` of `original_receiving_outcome_exact` to see which condition leaves the scope unfunded, then fix the stage-7 quote (`maintenance_stage_demand` case 7) accordingly; then add a focused test beside `peer_presence_capture...` (two peers, terminal outcome, root length 2).

## Relay findings
- `os-hub:local-hub-owner` dev profiles `user-1`/`user-2` are only reachable through the session broker (`/_semio/dev/local-session`), which the bespoke `serve-sourcing-relay.ts` host bypasses.
- Usable sign-in: the shell's own hub form (`[data-semio-hub-sign-in]`, email/password, `os.hub.signIn.submit`), accounts `user1@semio.dev` / `user2@semio.dev` with the constants in `🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder`, provisioned with the hub binary `credential set` (password on stdin, `OS_HUB_DATA` = hub data root).
- Unconfirmed: that two contexts of the sourcing variant open the same hub document; the existing collab harness gets one by creating a space + artifact in the `s` shell.
- `journey-collaboration.ts` still has only the earlier relay steps, no sign-in part.
