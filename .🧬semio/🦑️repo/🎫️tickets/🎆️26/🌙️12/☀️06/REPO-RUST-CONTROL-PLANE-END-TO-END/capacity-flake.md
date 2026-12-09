# Capacity gate and custody flake

## Root causes
1. Stale `boot.json` anchor: TypeScript readers reclaimed live Rust grants whose `bootAtMs` was outside +-120000 ms of the anchor. A cached anchor in long-lived TS processes was never revalidated.
2. Rust waiter rows were never refreshed, so TS reclaimed them after 30 s; the gate then failed with "own capacity decision".
3. A torn or empty TS lock-owner file produced a hard `InvalidData`.
4. Marker-less or foreign-format grant rows (written by TS) made the whole Rust roster fail with `Ledger(Kind(InvalidData))`.
5. A grant reclaimed during a run ended as a bare `Custody(Kind(InvalidData))`.
6. The disk-controller state read had no tolerance for an in-flight atomic replacement and answered "Disk controller changed, retry" (exit 75).

## Fixes
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/⚓️anchor/🦀️.rs` (new): reconciles the boot anchor with the kernel boot time (clock-step stable).
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs`, `📋️rows/🦀️.rs`: `keep_waiter` lock-free mtime refresh; vanished file maps to WouldBlock.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs`: refresh waiter before acquire, re-enqueue when absent.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs`, `🤝️borrow`: bilingual (en/de) lost-grant error, also for a grant gone at retirement.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🔒️writer/🦀️.rs`: tolerant malformed owner, bilingual refusal after grace.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📂️roster/🦀️.rs`: foreign / marker-less rows count as stand-ins like the TS and status readers; unreadable waiter rows are skipped.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts`: `hostBootAtV1` revalidates its cache by mtime.
- Disk controller `💽️disk/🦀️.rs`: bounded backoff re-read of the state publication.

## Tests
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs` (4 new), `🧪️tests/roster.json` (bad-format now a counted stand-in), `🧪️tests/⚓️boot-anchor/reconcile.json` + `🟦️.ts`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/stress.rs`: 10 concurrent gate processes with a reaper emulating TS reclamation.

## Verification
- ledger crate 27/27, run-admission crate 20/20.
- Isolated ledger: `capacity-flake-loop.sh 30 6` = 0 failures.
- Shared real ledger, debug binary, 30 runs x 6 concurrent: two consecutive loops with 0 failures after the final build (earlier builds showed 1 to 2 failures per loop from the disk-controller read and from rows reclaimed by pre-fix long-lived TS processes of other agents; those processes keep a cached stale anchor until restarted).

## Coordinator note
The new graph mount witness writes atomically (temp + rename) and a mismatching read only falls back to re-observation, so it cannot produce a torn read. `repo graph --graph-policy=fresh` sealed generation 10 here without a custody error.
