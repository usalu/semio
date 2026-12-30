# 🍽️ Interactive-service reservation (MCP gateways)

## Finding
The mechanism already exists and is wired for `dev mcp stdio`: after its build the gateway calls `ScriptServiceCapacityV1.serve()` (`createMcpServingCapacityV1`, `🌉️mcp/📡️stdio/🎟️capacity/serving.ts`), the gate writes `servingSinceMs` into the `<id>.ladder` sidecar, and the ledger charge (`chargedHostMegabytesV1`, Rust `💳️charge::charged`) takes `min(idle, unobserved, serving)` for retained `interactive-service` grants. `begin()` rebooks the whole reservation (`rebuild`) before any admitted activity and `idle()` serves again afterwards (growth = charge follows observed footprint; `rebuild` = fair in-place regrow).

Live ledger (`~/Library/Caches/semio/host-capacity/grants/*.ladder`) showed `servingSinceMs` set on all three grants, so the declaration worked. The residual hold was the **policy size**: `memory.serving` = `{keepMegabytes: 512, keepBasisPoints: 15000}` charged `max(512, 1.5×observed)` = 512 MB per gateway holding ~205 MB (≈1.5 GB for three), and `capacity status` prints the 1024 MB *reservation* in "held back by", which hides the charge.

## Change
`🛍️products/🦑️repo/…/🏗️build/🔣️policy.json`: `serving` → `keepMegabytes 128`, `keepBasisPoints 12500` (footprint + 25 %, floor 128 MB, never above the reservation, grows with the observed footprint, whole reservation rebooked fairly on activity). 205 MB → 257 MB charge (was 512). Schema, TS, Rust and Python oracle unchanged (all read the shared policy).

## Tests
`🧪️tests/🧗️ladder/🧫️fixtures/🔣️.json` (+ cases: 1024 reserved/205 observed → 257; 1024/600 → 750; 900 observed → 1125); asserted by `🟦️.ts` (TS vs independent Python oracle) and `🦀️.rs`.

## Remaining
Policy is read by running processes at start; the policy file is part of the sealed snapshot, so the new charge applies to gateways admitted after promotion/reinstall. Not done: `capacity status` should print the charge next to the reservation.
