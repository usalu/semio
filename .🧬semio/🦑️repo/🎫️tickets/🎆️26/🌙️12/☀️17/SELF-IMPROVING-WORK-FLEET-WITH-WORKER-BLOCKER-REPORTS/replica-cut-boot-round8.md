# Replica cut boot safety and sidecar lease test, round 8

## 1. g1-m05 boot failure: `ReplicaCutPolicy` undefined

### Cause

`✂️live-cut/🟦️.ts` read `fleetSchema.definitions.ReplicaCutPolicy.const` at module top level. The replica entry (`🔁️replica/🟦️.ts`) imports that module statically, so the read ran at import time, from the schema file of the replica's own worktree. g1-m05 is a Windows replica that is far behind (`status`: no replica pid, boot `starting`, 7 attempts, `early: exit 70`, `lost.rounds` 13692, `publish-lag`/`rebaseline` blocked). Its tree held the new code but the old `fleet-status` schema, so every start died with `TypeError` on `.const` (exit 70) and the dry-import check refused every code at or above the pin. A behind replica could therefore never catch up: a deadlock (the schema it needs arrives through the replica that cannot boot).

### Readers of `ReplicaCutPolicy` (all checked)

| Reader | Binding | Status |
|---|---|---|
| TS `🔁️replica/✂️live-cut/🟦️.ts` | live read of the schema at import | fixed |
| TS replica `🟦️.ts` | only uses the publisher | refusal surfaced |
| Rust `🏃️daemon/🩺️report/🦀️.rs` (`LIVE_CUT`) | `include_str!` at compile time, `unwrap_or` bounds, lazy | already build-bound, unchanged |
| Rust `📥️readers/✂️replica-cut/🦀️.rs` | compile-time embedded SCHEMA, but `expect`/`as_u64().expect` panics | fixed: `bind(schema) -> Option<Bound>`, nothing is served when the schema does not carry the cut |
| compact runtime `🗜️runtime` | generated subset | `ReplicaCutRefusal` added and regenerated |

The sibling `🏮️status/🟦️.ts` reads `NativeBacklogReadPolicy` the same way at top level. Not changed (that definition predates every tree in the fleet); it should get the same treatment if a status schema change ever lands.

### Fix

- Policy bound into the code snapshot: `REPLICA_CUT_POLICY_V1` constant in `✂️live-cut/🟦️.ts`. It is promoted with the code and is never read from a file the replica is still catching up on. The schema stays the owner: a test proves the constant equals `ReplicaCutPolicy`.
- Typed, schema-owned refusal: new `ReplicaCutRefusal` definition in `fleet-status` schema (`code: replica-cut-schema-behind`, en and de), bound identically as `REPLICA_CUT_REFUSAL_V1` (equality tested).
- `replicaCutRefusalV1(schema)` is pure and never throws: the refusal is returned when the schema lacks `ReplicaCutRecord` or holds a different policy. `requireReplicaCutV1`, `writeReplicaCutV1` and the publisher take the schema as a port, publish nothing and serve nothing under a refusal (`tick` returns false, `refusal()` names the finding).
- The daemon says the refusal once as a `blocked` event (`path replica-cut.json`, `reason replica-cut-schema-behind`, message `en / de`), which lands in the origin error record that `why-not-ready` and the healer read. The replica itself boots and keeps syncing, which is how the schema arrives; the cut appears with the next turn after it matches. A refusal that stops the boot would reproduce the crash loop, so the boot is deliberately not blocked.
- Rust reader: `bind` returns `None` for a schema without the cut (typed absence, no panic).

### Tests

- `✂️live-cut/🧪️tests/🟦️.ts`: 6 pass (3 new: bound policy and refusal equal the schema, four behind-schema shapes refuse and write nothing, a child process imports the module and publishes nothing against `{definitions:{}}` with exit 0).
- `🗜️runtime` equality test: 6 pass. `🔬️checkout-test/🧭️replica/🧪️tests/live-cut.test.ts`: 2 pass.
- Rust `cg.sh test --manifest-path .../📥️readers/📦️packages/🦀️rust/Cargo.toml replica_cut`: 3 pass (1 new). Fleet-status crate: 5 pass.

### Not verified live

m05 stays down until its replica loads the new code (it needs the schema and code from a promoted snapshot or an operator adoption of the pinned code). After that the healer's existing `restart-replica` rule starts it; this change removes the crash that made it impossible.

## 2. Sidecar test "the sidecar does not end with its dead daemon"

Verdict: timing-dependent test, not a lifecycle defect.

- The lease of a launcher is renewed by the daemon at start and then every 5 s; the launcher leaves by design when the lease is older than `SIDECAR_TEST_LEASE_MS` (checked every 2 s). The test daemon blocked its loop 1.5 s after its own start with a lease of 6 s, so the only renewal was at the launcher start. Everything after (child restart on exit 75, two cold bun starts, kill of the daemon, a 3 s sleep) had to fit inside about 6 to 8 s. At load average 58 on this machine it did not, and the launcher left through the lease path (`lease-not-renewed`), which is the intended behaviour and the very thing the end of the same test proves. A second failure mode: the 1.5 s timer could fire before the sidecar had started at all.
- Fix at the root (test fixture, product code untouched): `🧬️daemon.ts` blocks when the sidecar is actually reported `running` (and writes its report first), not after a fixed 1.5 s; lease 30 s instead of 6 s; the final wait for the lease-driven end is 90 s. The assertion that a dead daemon alone does not end the sidecar is unchanged.
- Result: the single test passes twice under load; the whole `🧷️sidecars/🧪️tests/🟦️.ts` file: 32 pass, 0 fail.

## Blockers

None hit; none reported.

## Files changed

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`:

- `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json`
- `📚️library/🏗️build/🚢️fleet-status/🧬️schema/🗜️runtime/🟦️.ts`, `.../🗜️runtime/🔣️.json`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/✂️replica-cut/🦀️.rs`, `.../✂️replica-cut/🧪️tests/🦀️.rs`
- `🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts`, `.../✂️live-cut/🧪️tests/🟦️.ts`
- `🤝️shared-worktree/🔁️replica/🟦️.ts`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🧪️tests/🧬️daemon.ts`, `.../🧷️sidecars/🧪️tests/🟦️.ts`
