ready to land: /Users/ueli/semio-wave-sp/1203/R8/stage (land after G1: stacked on G1's shared files; Rust tick parity with N2/G1)

# R8: Rust twin of the scheduler tick (owner liveness, typed lost cause, one shared decision fixture)

## What changed (7 files, 3 of them Rust edits, 1 new Rust member, shared fixture)
Rust (`🗓️scheduler`, crate `semio-framework-repo-cli-verbs`):
- `⏱️tick/🦀️.rs`: `apply` now takes `Ports {pause, owner, ended, grace}`. New pure `lost_cause(age, owner, timeout, live, grace)` = the TS table: owner queued in the lock line never lost; owner gone lost after `deadOwnerGraceMilliseconds` (5 s, read from the liveness schema); verified-alive owner silent for `max(heartbeatTimeoutMs, liveSilenceMs)` (15 min); unverified owner at `heartbeatTimeoutMs`; the warden-pause shield only on the silent path (as TS). A gone owner whose process has a warden cancel record is lost with cause `warden` and the reason as `detail`. New `lost_reason` builds `lost:<cause>:<seconds>[:<warden reason, [A-Za-z0-9._-] only, 40 chars>]`. The owner is only probed after `min(grace, timeout)` of silence (no `ps` per fresh ticket).
- `💾️store/🦀️.rs`: a `lost` event with a cause is recorded on the ticket (`lost: {cause, silentMs, detail?}`, same shape as TS) and the finished `runner-lost` row keeps `reason`. Events without a cause (old journals) behave as before.
- `🔒️writer/🫀️owner/🦀️.rs` (new member, one 🦀️.rs): `Owners::state` (pid has no process or another `ps lstart` than the ticket recorded = gone; pid waiting in the lock line = queued, read once per transaction; else alive; probe cached `probeTtlMs`), `ended_by` (warden cancel records: own pid first, then records whose `ancestors` hold the pid within 15 min; malformed files ignored), `host_root` (shared with `read_pause`, which now uses it instead of its own copy), `grace()`.
- `🔒️writer/🚦️queue/🦀️.rs`: `queued_pids` (live waiters of the lock line).
- `🔒️writer/🦀️.rs`: `transact` builds the ports and passes them to both ticks.
Shared (stacked on G1's copies, bases = G1 stage bytes):
- `🧪️tests/🧭️lost-cause/🧫️.json` (new): 80 cases (ages at every boundary x owner gone|queued|alive|unknown x warden reason none|plain|needs-sanitizing|longer than 40), expected from the Python model.
- `🧪️tests/🧭️lost-cause/🐍️.py`: keeps the stdin mode; new `generate TIMEOUT LIVE GRACE` and `check FIXTURE`.
- `🧪️tests/🧭️lost-cause/🟦️.test.ts`: new test: the fixture equals the Python model, its constants equal the policy, and the TS tick decides every case as written.

## Proof
- Rust (`repo cargo --store=shared --configuration=prototype -- test --manifest-path R8-harness/Cargo.toml --lib`, nice 10, foreground-polled, real-copy land overlay `boot-R8`): 7 passed, 0 failed. New: `lost_cause_and_reason_match_the_neutral_fixture` (the same 🧫️.json, 80 cases, also asserts timeout/live/grace equal the schema/policy), `the_warden_reason_is_read_from_the_own_record_first_then_from_the_tree`, `the_owner_of_a_ticket_is_gone_queued_or_alive` (gone pid, parent with a different start token, own pid, malformed pid). Unchanged and still green: pause lifecycle (updated for the ports), lock-queue fixture, paused-holder fixture, pause receipt.
- The harness is a standalone crate (`R8/harness/`: lib.rs + Cargo.toml) that `#[path]`-includes the real staged store, snapshot, tick, writer (with priority, queue, owner, physical lock) and the real warden-pause module, with stubs only for `session_store`, the schema validator, `memory()` and the schemas read at runtime. It compiles the whole `transact` wiring.
- Python model: `python3 -I 🐍️.py check 🧫️.json` -> "model verified 80 lost-cause cases".
- TypeScript (G1 stage code, overlay): all 80 fixture cases decided identically (0 mismatches; `R8/harness/tscheck.ts`, bun run directly).

## Not done / risks
1. The real crate cannot be built right now, on live either: `repo cargo -p semio-framework-repo-cli-verbs` is refused before the compiler with `Rust crate semio-framework-repo-mcp exceeds its source boundary: 15 of 32 files, 396731 of 262144 bytes` (dependency of the verbs crate, unrelated to this stage). I could not prove the `-p` build, only the harness that includes the same source files. Run after landing (once that boundary is fixed): `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli-verbs --lib scheduler`.
2. Source-boundary size: the verbs crate now `include_str!`s the warden schema (94 KB) and the liveness schema (3 KB) through the owner member. If the crate has a byte budget near its limit this can push it over; the warden constants (`cancelled` dir, 1 h record age) have no smaller schema home today.
3. The TS lane's own test file could not run in the overlay (`requirePinnedTestToolV1("python")`: pinned uv not provisioned in a fresh overlay cache; `bun test` hit EMFILE); the equivalent assertions were run as a bun script and the Python check ran with the system python.
4. Windows: Rust owner detection returns "unknown" (no `ps`), so a gone owner is lost by the silence bound as before; macOS and Linux get the 5 s rule. The Rust twin renders no en/de lost sentence (the TS ticket client owns the error text); status JSON carries `reason` on the finished row as is.
5. Overlay `boot-R8` (4.7 GB, 6 mounted cache images) detached and deleted; no process left running.
