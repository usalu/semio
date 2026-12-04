# Peer Roster Cancellation Retirement Audit

The peer roster publication retains a cancellation token created as a child of the roster scope. Its `terminal_is_empty` witness omits the token, so both normal maintenance and app close remove the publication and implicitly drop the child token. This can release its node and parent alias outside a paid retirement turn.

The fix must cover both paths. Maintenance currently publishes and removes a successful roster in one turn; it needs an explicit committed/retiring state so repeated maintenance does not publish the same candidate twice while cancellation retirement blocks. Faulted and rejected publications need the same retirement. The generic close registry cannot supply the live roster scope to `ClosingOwner`, so app close needs a roster-specific path or an explicit witness-bearing interface. The child must be held in `CancelTokenRetirement`; each actual close must use its quoted allocation and work demand, retain blocked aliases and waiters, and return the final parent alias with `return_alias_step` against the exact still-live roster scope. The scope close must remain ordered after all publications.

`PeerRosterCandidate` currently clones the child token even though commit has already validated cancellation. The successful and rejected candidate paths implicitly drop that alias. Remove the unnecessary candidate token and avoid the temporary maintenance validation clone by borrowing the publication token, or return the aliases through explicitly witnessed paid turns. A regression should drive successful and faulted roster maintenance and app close with a cloned child held live, verify that the original publication remains retained until the alias is released, then observe the paid child allocation release and parent alias return while the scope remains live. Include restricted-grant and waiter cases, and assert actual heap release against receipts.

Files inspected: `plugin/👥️peer/🦀️.rs`, `plugin/🪜️maintenance-ladder/🦀️.rs`, `plugin/🪜️maintenance-ladder/📥️staging/🔒️close-ladder/🦀️.rs`, `plugin/🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs`, `plugin/🧵️instance/🏪️stores/📥️staging/🚪️ingress/🦀️.rs`, and `framework/🔨️modules/⏳️async/🛑️cancel/♻️retirement/🦀️.rs`.

## Implementation Status

The publication now retains cancellation custody through post-commit retirement, and shutdown passes the exact roster scope as the parent witness. Candidate and maintenance validation no longer clone the token. Shutdown separately retires retained faults and pays the final registry handoff. A focused native regression holds an alias during successful maintenance and during shutdown, then releases it to let retirement complete. Rustfmt parsed the changed files; native compilation and the regression await the shared build slot. The existing maintenance outcome handoff has not been independently audited for exact structural work accounting.

Independent language-neutral verification: `check-peer-roster-publication-close.py` reread the JSON law and passed 17 transitions in SQLite. They cover commit-once under a child alias, foreign Source denial of child and parent release, canceled-before-commit, and retaining the exact publication reservation until both claims retire. This fixture models the contract. The source-executing native integration test is still open.

## Static Custody Review

The runtime first-page path reserves and transfers the child to an accepted or rejected publication under one exact instance borrow without an intervening ordinary fallible operation. Maintenance now validates the outcome slot and exact ingress reservation before taking the original fault and publication. This preserves custody on those refusal paths. The subsequent maintenance handoff retains the pre-existing immediate registry accounting and is not certified as a Source-paid structural handoff.

`ControlledRetirement<Fault>` is already used with the same framework `Fault` type in the retained command job. Cancellation and fault retirement retain their original owners on blocked and refused turns. Rustfmt parsing succeeded; type checking and native integration execution remain outstanding. The smallest covering type-check target is `semio-plugin-instance-app --lib`, which brings in peer and the ladder transitively. The repository catalogue dry run could not acquire its runtime lock in this sandbox.

## Maintenance Outcome Handoff

Terminal maintenance now quotes and executes the original outcome transfer, publication-slot removal, occupancy changes, reservation clear and cursor updates in a separate one-item effect. Both destination and exact reservation are checked before custody moves. A short copy or work grant leaves the owners in place; a present original Source turn is carried into the effect. The integration regression checks a one-byte-short and sufficient one-item grant on the terminal original owner. The changed files parse; native compilation and the regression still need execution.

## Focused Linux Metadata Check

The current peer roster crate metadata compiled successfully with one Rust compiler thread and ten exact native extern identities recovered from the previously compiled peer metadata. The output is 86,215 bytes and the compiler reported two dead-code warnings. The replay uses the checked-in crate source and retained dependency identities in place. It does not link, run the focused integration law, or cover the app and maintenance crates. The n2 cache did not contain the app, maintenance ladder, instance stores, or tests-09-2 and lacked parts of their exact linkable dependency closures. Replay input is `peer-native-metadata-check.py` and the generated receipt is `peer-native-metadata-check.log`.

## Native Artifact Frontier

The current native peer source passed a one-thread metadata-only check against ten exact live n2 dependency identities; `peer-native-metadata-check.py` records the reproducible command and `🗑️generated/peer-native-metadata-check.log` contains its receipt. This does not compile app integration or execute tests. The native peer unit-test admission dependency is absent from live n2.

The check-profile archive `native-n2-metadata-only-verified-dec02.tar` contains ladder `02254b9c8c322ecc` with all 39 direct metadata dependencies and app `dee2379432386f1a` with 63 of 64 direct identities; app dispatch is unresolved. Both refer to archived peer `84520a2281b3c6fb`. Following resolved original Cargo fingerprint edges shows at least 16 owners on paths from that peer to ladder and at least 25 to app; 44 build-script, proc-macro, or alias edges remain unresolved. These are lower bounds. Old stores and other metadata cannot be combined with a newly compiled peer without rebuilding their dependent identities. Other verified archives contain historical Linux app variants, but no current coherent tested closure was established. The exact WASIp2 Cargo check subsequently passed the ladder, as reported by the coordinator. Native app integration and the added regression remain outstanding. See `peer-native-replay-audit-dec02.md` for the fuller inventory. The archives were not modified.

## Restored Native Lane

The verified n2 metadata restore recovered the app's original check fingerprint and the peer and ladder units. The successful 5-minute native three-Puzzle receipt names the same n2 lane and its dispatch unit `01b4a7b1c2a12cbb`. That matching dispatch metadata remains live outside the archive, so all 64 direct app metadata edges from the archived snapshot are now present. Current edits, resolved features, and profile still determine actual Cargo freshness. The previously successful command used the dev profile with debuginfo. The queued native app check was replaced before Cargo launch to remove unproven debug and incremental overrides and give the restored default check graph a chance to match.

## Linux App Typecheck

The real Repo-managed Linux Cargo check of semio-plugin-instance-app completed successfully after 462 compiler starts. The actual build checked peer, instance-ladders, instance-commands, and instance-app. Cargo reported the default dev profile with debuginfo and completed in 13 minutes 30 seconds. The generated receipt is codex-native-instance-app-admitted-dec02.log. The app emitted 124 warnings, and Cargo reported future incompatibility notices for the existing UI contract crates. This verifies production typechecking across the native publication path. The focused publication fixture still needs to link and execute.

## Native fixture code generation

The focused native test run compiled 433 units, including the production instance app and the fixture support packages. It stopped before the test binary because rustc for semio-plugin-tests-06 received SIGTERM while emitting code. The exact invocation used threads=0 and debuginfo=2, with no Rust compiler error. The real host warden recorded a local-unit danger cancellation at 18:57:01 UTC with 3,376 MB attributed to that subtree. The verbose receipt is codex-native-peer-roster-admitted-dec02.log.

A warm retry is queued. It adds debug=0 and one compiler thread with serial backend code generation only for the measured tests-06 crate, retaining the existing package-scoped limits for the test root. This leaves the rest of the compiled dependency cache and the production profile unchanged. The new receipt is codex-native-peer-roster-serial-codegen-dec02.log. The test has not executed.
