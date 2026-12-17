# Native Upgrade Deadlock (g1-m02, m07, m10, m16, m18)

## Root cause
1. The old daemon (script engine) ran the snapshot upgrade (`upgradeToSnapshot` -> `recoverNewerCodeV1`), wrote `newer-code.json` step `restart`, armed `.cache/f/boot/sealed-run.json` and exited 75.
2. The boot stage (`🥾️entry/🟨️.mjs` `cycle`) then selected the native engine (`native/repo`, binary 5b809c, gate pass). Only the TS supervisor (`🛟️supervisor/🟦️.ts` `supervise`) consumes `sealed-run.json`; a native daemon never reads it and never rewrites `newer-code.json`. The record therefore stays `recovering/restart` for ever and the request stays unconsumed.
3. The native binary 5b809c has no snapshot upgrade, no journal-gap-jump (capability only `snapshot-resume`) and applies nothing (cursors in compacted segments). Its only way to new code is the native takeover/adopt of the boot stage (`adoptNativeV1` at every boot cycle, `takeoverV1` after 30 min uptime), which only stages a binary of `<store>/v1/native/<target>/<rec>/` that carries a valid `promoted.json` marker. No record carried one (keep:4 pruned the earlier promoted ones), so `nativeUpgradeV1` answered `none` and plain restarts changed nothing. Directed orders with `mode` are refused as `shape` by their old boot stage.
4. The healer (`healAdoptVerdictV1`) returns nothing for a native peer except for an older boot program, so no escalation existed.

## Lever applied
`promoteNativeV1` via `boot.mjs promote --store /Users/Shared/semio-store --target darwin-aarch64 --sha256 941e1b24... --flight FLEET-SSH-MESH-AND-SELF-HEALING`: marker `native/darwin-aarch64/001797347142863-941e1b24a4a8e36a/promoted.json` (source digest a58221d0c4ce, published by g1-m13, the newest record). Then plain restart orders (no `mode`, sequence 1797349086) for the five origins; all answered `restarted`.

## Outcome (about 35 minutes later, 2026-12-15 ~16:55)
Not moved yet: all five attest `code`/`daemonDigest` 5b809c526004 (sync true), sidecars.json unchanged, ports 22977 closed on .80 .81 .143 .192, `newer-code.json` unchanged. The boot stage of these machines (version unknown, old: refuses `mode`) evidently does not adopt the promoted native binary at boot. Other machines (m12/14/15/17/server on 9c2155) did move earlier through the same promotion route, so the promotion marker is the correct store lever for boot stages that know it; for these five the remaining store lever is the boot channel (pin `bootstrap/event-pins.json` -> bfbbf33f...), which only works once their boot stage supports the channel. If they stay on 5b809c, they need one local action (install/stage-native or deleting `native/repo` so `gateNativeV1` fetches the most attested store binary, or `engine` word `script`), which cannot be done through the store.
Mesh `call <origin> status` was not possible (no sshd on 22977).

## Fix in current code (bounded, with escalation)
- `🥾️entry/🟨️.mjs`: `deadRecoveryPolicyV1`, `deadRecoveryVerdictV1`, `settleDeadRecoveryV1`, called as boot step `settle-dead-recovery` in every cycle once the engine is decided: a `recovering` record whose deadline plus 60 s grace passed (900 s after `atMs` without deadline), or any `recovering` record while a native engine starts and a `sealed-run.json` waits, becomes `exhausted` (local and store copy) and the unservable request is removed; `exhausted` resets attempts for the next script-engine recovery and is visible to the healer.
- Rust twin `dead_recovery_verdict` in `🥾️entry/🦀️.rs`; schema `DeadRecovery`/`DeadRecoveryCase` + fixture `deadRecovery` (9 vectors); Python oracle in `🧪️tests/🐍️.py`; declarations in `🟨️.d.mts`.
- Not done: healer escalation for native peers behind the newest promoted binary, auto-promotion policy.

## Tests
- `🥾️entry/🧪️tests/💀️dead-recovery/🟦️.ts` via repo test_file: 4 pass, 0 fail.
- Python oracle: the dead-recovery checks pass (an unrelated manifest check `gate-closure` fails already).
- Rust twin test (`the fixture` in `🥾️entry/🧪️tests/🦀️.rs`) written but NOT run (host capacity queue; the TS run alone took 30 min).
