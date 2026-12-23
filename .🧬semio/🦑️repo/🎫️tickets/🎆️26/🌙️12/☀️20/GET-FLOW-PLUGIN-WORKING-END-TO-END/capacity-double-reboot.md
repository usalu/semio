# Two quick reboots reclaimed every native grant (23 Dec)

## Cause
The anchor (`boot.json`) told boots apart by uptime and boot instant only. The second boot came 140 s after the first and its first reader already had a larger uptime than the stored 74 s, so both implementations kept the old anchor (native: 140 s is inside 74 s + 120 s tolerance). Native grants carry `kern.boottime`, more than 120 s away, so live grants were judged foreign and reclaimed: "The capacity grant vanished from the ledger".

## Fix
1. **Boot session identity.** `bootSession` in the anchor: macOS `kern.bootsessionuuid`, Linux `boot_id`, lower case. Schema `BootSession` (identity) and `BootAnchor` (capacity). With a readable identity the anchor stays exactly when it names this boot; no time window; a stepped wall clock changes nothing. Without one (Windows, macOS without Bun) the old rule applies. An anchor without identity is replaced by a reader that has one.
2. **A live holder is never dropped on a boot mismatch alone.** A grant whose pid and start time match the process table is current. TypeScript: `GrantLiveness.startSeen`, `hostGrantBootFactsV1`, used by the roster (also foreign rows), nested lookup, inheritance and handover. Native: status reader, parent test-file grant, own receipt, borrowed receipt, attached roots.

Shared vector: `⚓️boot-anchor/reconcile.json`, with the case of this night. Oracle for the identity: `sysctl` / `cat boot_id`.

`📊️ledger-update.json`: the case "known prior boot" asserted the opposite of rule 2 (live pid with its start time, reclaimed). A process of an earlier boot cannot be alive, so it now expects the row held, and a new case covers the dead owner of a prior boot.

No new messages, so no new texts.

## Old and new processes until the next install
- The installed native binary ignores `bootSession` and writes only `bootAtMs` and `uptimeMs`, and only when its old rule finds the anchor stale.
- A new TypeScript process replaces such a row once, with the identity. The old rule then finds that row current, so they do not alternate.
- If the old binary reads first after a quick reboot, it keeps the stale anchor until any new TypeScript reader (the warden starts from source) replaces it. In that gap the old binary's status reader can still call live grants foreign.
- TypeScript processes already running keep their old code until restarted. They never rewrite an anchor of this boot.
- `Protocol`, `Grant` and `x-contract` are unchanged, so the installed binary keeps accepting the schema.

## Tests
TypeScript: boot-anchor 9, ledger-update 5, inheritance 19, identity 20, pid-reuse 3, fence 5, agents 13, blockers 6, warden handover 4, top-mark 3, footprint 3, physical-charges 1, schedule-law 2: pass.

Failures in files and definitions this change does not touch (not compared with a clean baseline):
- `🪤️foreign-row`: the format fingerprint of `Grant`/`Handover`/`Phase`/`GrantFormat` differs; none of them was edited here.
- `🛡️grant-covers-life`: missing export `wardenAdoptionDispositionV1`.
- `📖️status` tests: "Warden publication uses the inclusive clock window".

The adapter suite `🧪️tests/🤝️handover` does not run under `bun test` and was not run.

**All Rust is uncompiled and untested** (`⚓️anchor`, `📖️status`, `📜️receipt`, `🤝️borrow`, `📎️attachments/ownership.rs`, identity `boot_session`, both anchor tests).

## Open
Windows offers no identity; only rule 2 protects there.
