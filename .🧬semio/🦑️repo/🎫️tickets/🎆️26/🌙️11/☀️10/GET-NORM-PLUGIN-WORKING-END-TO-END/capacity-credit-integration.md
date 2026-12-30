# Capacity Process Credit Integration

The schema defines a bounded ProcessObservation in GrantStats. The sampler reports included PIDs own footprints from the same platform values as the total; a publisher checks each candidate PID identity before and after the sample, then writes proof and total in one stats record. The TypeScript reader, Rust fleet status reader and Rust admission roster validate owner identity, unique PIDs and total bounds before accepting it.

Both decision implementations group equivalent tree observations before subtracting process overlap. The payer is ordered before the real graph service, identified by interactive-service operation and graph-service label; the shared fixture uses a service ID that sorts before its payer. Unknown and invalid proofs receive zero credit.

The real default heartbeat and TypeScript grant reader passed in run 20261220T110803300Z-54440-njswu4 (1 test, 5 assertions). Unit tests covering shared two/three-grant cases, identity reuse, SQLite, and Darwin/Linux/Windows same-sample measurements passed in 20261220T110716573Z-53200-jf1adt (9 tests, 33 assertions). Existing observed-tree tests passed with the earlier build in 20261220T110012459Z-42500-8rpjhi. Rust decision and ledger suites remain queued for host capacity; native compilation and parity are not yet verified.

Production files changed: schema/🔣️.json, schema/🗜️runtime/🟦️.ts and 🔣️.json, sampling/🟦️.ts, decision/🟦️.ts, decision/observation/🟦️.ts and 🦀️.rs, gate/🟦️.ts, gate/status/🟦️.ts and 🦀️.rs, gate/roster/🦀️.rs, and tests/process-credit/🔣️.json and 🟦️.test.ts (all under host-capacity). The ticket production-credit.test.ts exercises the real heartbeat and reader.

The runtime projection was regenerated with GrantStats and its process and tree dependencies. An initial native attempt to test the two projects via graph-backed repo run was blocked while building the project graph; it was replaced with a single admitted repo cargo test selecting the capacity decision, capacity ledger and fleet status reader context packages. The combined job remains queued for 3232 MB host capacity. A targeted TS typecheck could not enter host admission and was cancelled rather than adding a second competing wait.

## Exact Changed Paths

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📂️roster/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️process-credit/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️process-credit/🟦️.test.ts`

The real gate two-grant test passed in 20261220T111149048Z-62309-ik7jiz (2 tests, 10 assertions). The worker is the current process in this isolated test; a separate-worker E2E and native Cargo parity remain pending.

The runtime projection matches its generator (20261220T111311530Z-64580-pybemf), and an independent Ajv check accepted a valid native GrantStats process proof and rejected a malformed PID (20261220T111347372Z-65612-jf9s2s). Both TS and Rust decision paths consume the neutral overlap cases, but Rust execution awaits host admission.

The production test now launches a distinct short-lived repo worker, attaches it to the caller, measures it in both live grant observations and checks one bounded overlap with the caller still fully charged (20261220T111449092Z-67328-x48gjq, 2 tests, 10 assertions). Both grants are hosted by the test process; a graph-service process hosting a worker while a separately rooted caller pays remains to be verified in the larger E2E. Shared fixture now covers disappearance and PID reuse; TS passes 10 tests, 37 assertions (20261220T111535792Z-68413-i7t9da).

The combined native test reached Cargo but its first serde_core build waited over four minutes in unit-cache Bun wrapper PID 20978, with no child compiler and 0.27 s CPU. Bounded sample 20261220T115115656Z-28878-e079r1 showed the wrapper main thread blocked in openat. Its exact owner run was cancelled, and all three owned processes were verified exited. The same three-package selection was resubmitted through repo cargo with SEMIO_UNIT_CACHE=off, session 64054; it is waiting for host admission. No compiler diagnostic or native parity result has been obtained.
