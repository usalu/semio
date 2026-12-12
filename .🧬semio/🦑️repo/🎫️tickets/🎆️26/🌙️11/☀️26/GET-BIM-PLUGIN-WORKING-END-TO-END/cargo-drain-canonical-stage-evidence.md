# Cargo Drain Canonical Run Custody

The ticket-only `cargo-failure-custody-stage.patch` uses existing `runDirectoryV1(workspace,id)` from `🏃️process/🏗️build/📜️run-record/🟦️.ts`, which delegates to the configured machine state and the sealed-checkout handling in `runsDirectoryV1`. The staged native owner supplies its existing workspace authority, `options.ledgerWorkspace ?? options.liveSourceOrigin?.workspace ?? policy.cwd`; the repository compiler wrapper explicitly sets `ledgerWorkspace` to its root. If a lower-level caller does not supply a workspace matching its run root, the candidate refuses recording explicitly and leaves its existing build failure unchanged.

The writer validates the inherited run ID, requires the environment directory to resolve lexically to that canonical run path, rejects a symbolic-link final directory, obtains the real parent and real run paths, and requires their physical relative path to equal the single run ID. It requires the existing matching running run record, then opens unique bounded slots under that directory. The inherited parent run path is intentionally usable by legitimate nested children; it does not demand that a descendant share the launcher PID. This is path containment and the existing inherited-run convention, not a cryptographic ancestry assertion, and it does not claim atomic protection against another same-user process swapping directories between checks and open.

Managed fixture `20261210T062150401Z-21104-sxvn5g` imported the real resolver from the live repository and exercised the exact helper bytes in the patch. It saved failure and cancellation, emitted no record on success, explicitly reported injected write refusal, handled an unparseable line and 250 warning lines preceding a late linker error, replayed after removing a mock lane, and accepted a separate nested child inheriting the managed run. It refused absent ID, absent directory, a forged matching-name run folder outside the canonical root without writing there, and a symlink final directory. The real termination and symlink tests ran on macOS only. Prior lower-level fixture `20261210T062051665Z-7779-9q66p0` tested finite bounds, collision and partial/overflow discovery. Independent AJV closed-schema validation after the managed run ended passed `20261210T062157051Z-22073-khzuvn` for all three persisted records.

Current observed native owner SHA-256: `f2020e46b961044c354cda5ebbecd839fb27f74f21859343e5c191f73c9e3c69`; staged preimage `f2020e46b961044c354cda5ebbecd839fb27f74f21859343e5c191f73c9e3c69`; staged postimage `f54ee7e04f84e4d43ee5111c82e5bbfd155288a61e42ee0d27ffd29c29183216`. Read-only `git apply --check` through repo passed `20261210T062051654Z-7778-6ws6or`. Recheck before any adoption. No live source was modified. Earlier staged evidence files describe superseded patch hashes; this file is authoritative for the current candidate.

The staged owner was not imported or typechecked in its full registered 3 GiB image fixture, and no real Cargo workload or active native run was touched. An unavailable run directory, write failure before a slot can be created, a full output sink, or SIGKILL before the finalizer cannot produce a guaranteed durable refusal; the reader reports absent/incomplete/overflow as applicable. Existing run retention applies and no compiler lane is pinned. An actual adopted owner integration test, typecheck and platform checks remain before treating this as proven end to end.

Fingerprints:

- `cargo-failure-custody-stage.patch`: `38e52568c17b9b0e0d763c3ea22c1423abc601fc3de4a21181e537f0ce800987`
- `cargo-failure-custody.ts`: `2ec0fc13af766675d1d14ba6622f51b58a16f6a0afa524eff4680619e225d549`
- `cargo-failure-custody-schema.json`: `b67153b14dbac49bf695d27f6965fc871c5e003581e373e776145fbba5191c97`
- `cargo-drain-fixture.json`: `82d8b54d7815d34a3c6282f9208273ba3815dfbaeeeb4e618602a6c78bc9a82a`
- `cargo-drain-managed-test.ts`: `f31a596f7c568847919e57a837b1414080d41f3cc6b033ca275b623494cf30b3`
- `cargo-drain-real-child.ts`: `2b9d57d220bf18442ef932b25cb196323d60b64e54d595cde3d80ec968e7e70b`
- `cargo-drain-oracle.ts`: `ec32d3069152939df8caf42478932ac0478a8e4b454ad0860f93917de2d4dc42`
