# ✋️ The hold `native` does not hold

Read on 27 December. Nothing was tried. The repair is **not** built.

`✋️holds/🔣️holds.json` holds `native` with `released: []`, so no fleet machine should install or promote a published native binary by itself. Most running code never asks.

Paths are below `…/🤝️shared-worktree/🔁️replica/`.

## Who installs or promotes without asking

### Start program 57 as installed (`entry/boot.mjs` of the machine)
| Line | What |
|---|---|
| 1406 | boot cycle: `adoptNativeV1` → `upgradeNativeFromStoreV1` (1286-1288) |
| 1408 | boot cycle: `gateNativeV1` with the store (1292-1297) |
| 823, run from 928 | a script daemon is running: `upgradeV1` → `gateNativeV1` with the store |
| 860, run from 927 | a native daemon is running: `takeoverV1` → **promotes** the running binary, then installs the newest |

Live `🥾️entry/🟨️.mjs` asks at 823, 858, 1428 and 1430 (`nativeReleaseHeldV1`, 1300). It has the **same number 57**, so it reaches no installed machine.

### Script daemon
`🟦️.ts:4107-4115`, `upgradeNative`, called every few seconds from `upgradeTimer` (4864): calls `boot.upgradeNativeFromStoreV1` with no hold check. The boot module it imports is the **live** one in the worktree, but the function itself does not ask; live asks only at its own callers. It does not promote.

### Native daemon
- **Source today:** asks. `🏃️daemon/🛟️supervise/🦀️.rs:370` guards both `promote_running` and `upgrade_from_store` (376) with `native_release_held` (`🔄️native/📤️publication/🦀️.rs:401`).
- **The binary installed on the hub** (21 December, sha `b39454b6…`): contains `holds.json` and `promoted.json` but none of `file-missing`, `file-invalid`, `not-fleet`, `not-declared`, `withdrawn.json`. So it very likely has no hold check **and ignores withdrawals**. This is a string search, not proof. Binaries of other machines were not looked at.

## Which code would ask

| On the machine | Obeys from |
|---|---|
| Start program | **58** (`promote-hold-stage`, not live) or **59** (`entry-guard-stage`, not live). A fresh install of live 57 also has the check; an existing 57 does not get it |
| Native binary | a build from source that has `native_release_held`. First committed in `50d29c53c11` (27 December 04:35). No binary known to me was built after that |
| Script daemon | no version. Not even 59 covers `🟦️.ts:4115` |

Not held on purpose, at every version: `stage-native`, `promote` and the gate's `adopt`, which a person or a coordinator calls.

## The smallest repair

1. **Script daemon (the only hole a landing alone can close):** one line in `upgradeNative`, before the call at `🟦️.ts:4115`:
   `if(boot.nativeReleaseHeldV1(replica.settings.worktree))return;`
   plus a case in the hold's tests. It takes effect when the daemon reloads; nothing is installed.
2. **Installed start program:** only a higher number. 59 does it, no extra work.
3. **Installed native binary:** no change in the repo reaches it. It needs a newer binary.

So until every machine has 59 **and** a newer binary, the only reliable brake is: **promote nothing**. When a binary with the check is wanted on the fleet, promoting it is also what carries the check to the old daemons; decide that knowingly, because `withdrawn.json` will not call it back from them.

A cleaner form of 1 for later: ask the hold inside `upgradeNativeFromStoreV1` and `promoteVerifiedNativeV1` themselves, so that no caller can forget it. That changes their signatures and tests, so it is not the smallest.
