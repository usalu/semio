# Persistent State Binding Across Reboots

## Symptom

Launch `cutn-4` built everything and staged all 4 Sourcing components. Opening the instance then failed with `Persistent state backing changed from original binding` (`💾️state/🟦️.ts`), and the launcher exited with `dev.playground.prepared-playground-child-failed`.

## Root cause

The binding record `.cache/b/p/m/persistent-development.json` stores the backing file's identity: allocation, receipt hash, `dev`, `ino` and `size`. The open path compared it with the live values by exact JSON equality.

The host had rebooted since the record was written on Dec 5. The image receipt names boot `7D35…`; the current boot is `B995…`. macOS renumbers APFS devices on every mount, so the same `fixed.dmg` now reports `dev=16777259` instead of `16777255`. Inode, size, receipt and allocation were all unchanged.

The image layer already allows this case. `📤️publication/📸️observation` accepts a device change across boots and refuses one within the same boot. The persistent-state binding did not follow that rule, so once the machine rebooted, every machine's development state became permanently unusable.

## Fix

- `💾️state/📥️recovery/🟦️.ts`: new `persistentStateBindingContinuesV1(prior, current, rebooted)`. It requires the same keys and equal values, except that `dev` may differ when `rebooted` is true.
- `💾️state/🟦️.ts`: `rebooted` is true when the receipt's `bootSession` differs from `readNativeBootSessionV1`. After a successful open the binding is rewritten with the current device, as before.
- Tests: `💾️state/🧪️tests/🔣️.json` gains `bindings` (8 language-neutral cases: identical, remount after reboot, device moved within a boot, replaced inode, resized, other allocation, other receipt, missing field). `🧪️tests/🟦️.ts` checks each case against both the implementation and an independent SQLite oracle. The suite passes 8/8.
- The sealed implementation was promoted (`f19ac4a8c2d7`), and Sourcing was relaunched as `cuto`.

## Observed in passing

`repo test-file` queued this 5-second file on the fleet for 540 s ("running on another machine" / "waits for a machine", repeated) before falling back to a local run. Remote offload should give up after a short wait when no worker accepts the file, not when the whole deadline expires.
