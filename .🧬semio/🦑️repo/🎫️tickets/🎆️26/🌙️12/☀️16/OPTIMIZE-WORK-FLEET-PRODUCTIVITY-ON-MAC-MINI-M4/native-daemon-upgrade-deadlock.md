# Native daemon upgrade deadlock (2026-12-18)

## Root causes
1. Store upgrade path dead fleet-wide: `nativeUpgradeV1` / `upgrade` only consider records with a valid `promoted.json`; only the manual verb `boot.mjs promote --flight` writes one and nothing calls it (no record in `/Users/Shared/semio-store/v1/native/darwin-aarch64/*` holds a marker).
2. `rebaseline` hold without bound: a replica whose rebaseline never completes (the bug fixed in the daemon since 22:35) can never take the fixed binary; its own build is blocked by stale replicated content.

## Design
- Schema `Publication`: `rebaselineHoldMaximumMilliseconds` (30 min, from the mtime of `boot/rebaseline.json`; `Hold` takes `rebaselineAgeMs|null`) and `promotionDwellMilliseconds` (30 min).
- `Verification` (fixture `verify`): a running daemon promotes the record of the binary it was started from when it is healthy (gate ok for that sha in JS, `healthy` supervision in Rust), no rebaseline is in force at all, and it ran the dwell. Flight id `dwell:<origin>`. JS: `nativePromotionDueV1`, `promoteVerifiedNativeV1`, called by `takeoverV1` (boot supervisor, every `takeoverMs`) before the upgrade look. Rust: `promotion_due`, `promote_running`, called by the supervisor's native thread before `upgrade_from_store` (running = installed file not newer than the daemon start, built from the record's sources when embedded).
- Stage-at-start (`adoptNativeV1`, `gateNativeV1`) shares `nativeUpgradeV1` and so the promotion rule; it is never held (no running daemon), so the bound only matters for takeover.
- Nothing is promoted by hand; a promotion needs one machine's healthy 30 min run of exactly that binary, the fleet keeps self-check + dwell + quiet on adoption.

## Record check (001797630413847-e886b2f74172450a, sourceDigest d5f6062c507c, 22:46:54)
Live tree native digest now 7dd2a9f93a8f (tree moved, cannot be compared). Binary contains `daemon.replica-resumed`, `daemon.authority.progress`, `gitMaximumGapMilliseconds` (earlier edits of the same series), so it is newer than the 21:32 record (6979a23e). The fix files `⚙️engine/🦀️.rs` (22:32:55) and `🏃️daemon/🦀️.rs` (22:33:06) are 14 min before the publish; the `open_queue` change leaves no string in the binary, so it cannot be proven from the digest whether the cut contains it. Treat that record as unproven; a record built after the daemon tests (22:43) is certain.
