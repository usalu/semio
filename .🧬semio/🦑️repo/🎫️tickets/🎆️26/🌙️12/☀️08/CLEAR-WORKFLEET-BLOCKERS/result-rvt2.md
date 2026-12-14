# RVT2: publish ground, retirement audit, unsealed native (13/14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## Done

1. **Publish ground (schema first, both twins, shared fixture, python oracle).**
   - Tiers schema: `PublishGroundPolicy` (minimumTracked 1000, survivorBasisPoints 9000, retryEveryMilliseconds 2000) and `PublishGroundCase`. Reasons in order: `unsealed`, `basis` (basis not journal), `register` (files < 90 % of `manifestRows + missing - extra`, the MDG `manifestJudged` correction), else `ok`; only `ok` publishes.
   - Rust `publish_ground_verdict`, TS `publishGroundVerdictV1`, python oracle in `🧪️tests/🐍️.py`, fixture `publishGrounds` (15 rows incl. the m01 case: basis none, 822k manifest, 200k files).
   - Fixture row "rows kept out by verdicts" (coordinator item 1) was wrong against the schema formula (expected 1.1M, files 900k is below 90 %). Formula kept (MDG contract); row now files 990000 -> ok, plus a new row files 900000 -> register. Rust 24/0, TS tiers 289/0, python oracle 107 vectors 0 mismatches.
   - Rust engine: `Replica::publish_ground`, gate in `publish_paths` (a register disagreement during an active rebaseline stays with the rebaseline mechanism; `unsealed` and `basis` always hold), figures refreshed with `register_lag` and every 2 s while the ground is not ok. TS twin: `publishGroundV1` in `publishRoundV1`, same figures as `registerLagV1`.
   - Attested (coordinator item 2): attest schema field `publishGround` (enum), Rust attester `Snapshot.publish_ground` fed by the daemon fleet snapshot, TS `FleetAttestationV1`/`AttesterSnapshotV1` and the TS attester tick.
   - Scenario tests: engine `a_replica_publishes_nothing_while_its_manifest_is_not_proven_by_the_journals_and_states_why`, `a_binary_that_is_not_sealed_runs_receive_only_and_publishes_nothing`, `a_register_below_the_manifest_behind_a_large_apply_queue_publishes_nothing_until_it_caught_up`; TS `rebaseline.ts` "a register below the manifest behind a large apply queue publishes nothing ...".

2. **Retirement audit.**
   - Attest schema `RetirementAudit` row {kind retire|arm|lift|probation, atMs, code digest, record (by, reason, hlc)} in `origins/<origin>/retired.audit.jsonl` next to `retired.json`; `RetirementAuditCase` + fixture `retirementAudits` (5 vectors), python oracle, TS and Rust vector tests.
   - TS `writeRetirementV1` and Rust `write_retirement` append the row (fsync) before replacing the record; every writer (tools, daemon lift, probation re-retire, arm) goes through them. Code digest = code digest of the writing process (TS module digest, Rust exe sha256). `readRetirementAuditV1` / `read_retirement_audit` skip torn rows. Tests: TS "every write of a retirement record appends ...", Rust twin.
   - **Autolift path closed:** `retireAfterProbationBreachV1` and Rust `retire_after_breach` (the product's own stale-put retirement) wrote `autoLift: true`, so any healthy daemon would lift it again after 10 min drained. They now write no `autoLift`: only a person or the coordinator lifts. `RetirementPolicy` doc updated (EN/DE). Tests updated (TS retirement-lift, Rust daemon retirement). Ticket tool `sw-retire.ts arm` now refuses records whose reason starts `stale-base-write` / `probation:` unless "force".
   - Still not provable: who lifted m03 at 19:13 (the history before this install is not kept).

3. **m01 daemon / unsealed native.**
   - Finding: the boot program (`nativeEngineV1`, entry mjs) runs `SEMIO_FLEET_REPO` or `native/repo` with engine word `rust` without any check against the store, and `native::build` stages a binary built on the machine under the digest of its sources. Boot floor (`pinFloorV1`) only filters the fallback ladder of the script code, never a native. So a locally built binary can run as the publishing daemon; d9059310ae1f is most likely such a binary (not in bootstrap/code, fleet/install, fleet/green). Not proven, the binary is on m01.
   - Fix in the daemon (it decides at boot, whatever started it): `code::store_holds` (seals only), `native::sealed(store, exe sha256)`; `run` sets `replica.unsealed` when `Options.sealed_only` and the binary is no sealed binary of the store. Unsealed: follows and applies receive-only (`receive_only`), publishes nothing (`publishGround` unsealed), notice `daemon.unsealed`. CLI `replica run` passes `sealed_only: true`; tests and selfcheck pass false. Test: `only_a_binary_that_a_sealed_snapshot_of_the_store_holds_is_sealed`.
   - Not changed: the entry mjs itself (no twin needed; the check lives where the binary runs).

4. **Python oracle provisioning (coordinator item 3).** jsonschema is already declared: `pyproject.toml` dependency group `test`, locked in `uv.lock`/`🔒️dependencies.json`, project `workspace` in the toolchain registry has groups dev+test. The managed environment is just not synced on this host (`.cache/b/d/python/environments` absent), so `testPythonV1` falls back to the system python. Remedy is `repo dependencies ensure` on the host, not a new declaration; I did not run it (large install).

## Verified by

- Rust: tiers 24/0; engine `--test scenarios` 136/0 (11 ignored, pre-existing); attest 19/0; native 15/0; `check` daemon `--tests` and repo-cli replica-verbs `--tests` clean.
- Rust daemon `--lib` (43): 43/0 with the gate disabled, 43/0 once with it, and in two other full runs one or two timing flakes (`a_long_walk_of_a_retired_replica...` "a walk turn took 848 ms", `a_mass_delete_pauses...`) that pass alone. mass_delete failed three times in a row before the 2 s retry of the ground figures (stale 60 s "register" figure), and not since; flake risk under load remains.
- TS: tiers 289/0, attest 185/0 (incl. audit test), retirement-lift 2/0, rebaseline 9/0 (incl. the new ground test).
- python oracle tiers: 107 vectors 0 mismatches (system python3 with jsonschema).

## Not done / not run

- Entry suite not run (no entry file touched). Replica TS tests other than rebaseline/retirement-lift not re-run (engine of TS touched only `publishRoundV1`, `registerLagV1`, attester tick).
- Daemon/attest integration tests (`--test`) only compiled.
- Engine crate source is now about 260.9 KB of the 262144 byte boundary (1.2 KB headroom).
- Retirement audit is per store, not relayed with `retired.json` between stores.

## INSTALL REQUEST (RVT2)

- tiers: schema, Rust, TS, python oracle, fixture (publishGround, retry policy, RetirementPolicy text)
- attest: schema, TS, Rust record + attester, tests, fixture
- replica: TS 🟦️.ts, tests rebaseline/retirement-lift; engine 🦀️.rs + follow; daemon (🦀️.rs, fleet, retirement, texts, selfcheck, tests); supervisor 🔏️code; native 🦀️.rs + tests; repo-cli replica-verbs `▶️run`
- Needs a flight, native + restart-replica on every worker; after the install a native not sealed in the store only receives.
- Tool: ticket `sw-retire.ts`.
