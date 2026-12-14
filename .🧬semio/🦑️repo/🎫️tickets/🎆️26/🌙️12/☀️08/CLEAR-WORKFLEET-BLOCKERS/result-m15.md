# M15: why g1-m15 stays at manifestBasis save, sync false (13 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## Finding
- m15 attest.json (daemon 9213f40bf2a4, flight 75, boot 38, gate ok, replica pid alive, queue incoming 1, unappliable 0, files == expected 457001, publishCode 3) carries `manifestFinding`: "the state claims 353746 rows and rebuilds 352992 after 1 refolds". There is no proof pass running and no fallback; the daemon is healthy but never tries to prove its manifest.
- Cause (product bug, R/⚙️engine/🧾️proof/🦀️.rs `judge_loaded_manifest`): when the ledger `.cache/f/boot/proof.json` on the machine says a refold completed (or two failed), the open skipped the read-only proof and only recorded the finding. m15 got that ledger from its old-code collapse (10:57 to 11:00, refold 1). Its saved proof and its rebuilt rows differ by 754 rows (the state was saved before the loose-object drain / rule changes), so every restart ends in the finding: `journaled` stays false (basis save) and `sync_complete` requires `manifest_finding.is_none()`. Nothing ever clears the ledger except a successful proof, which never runs. m03, m12 and m01 are fine because their ledger was empty and the proof ran.
- Machine state is not healable with the gate verbs: status, restart-replica, collect, adopt, resume, reap, stopped cannot delete `.cache/f/boot/proof.json`; a restart would only reproduce the finding.

## Fix (product, schema unchanged)
- `judge_loaded_manifest` no longer returns on a spent ledger: the proof (read only) always runs.
- `explain_difference`: the ledger gates only the destructive refold. Spent ledger + difference that cannot be named: finding `manifest-unproven` as before (sync stays false). Spent ledger + named lost rows: the rows are put back into the manifest and queued individually (the existing under-a-thousandth path), `journaled = true`, basis journal, ledger cleared.
- Test rewritten (R/⚙️engine/🧪️tests/🦀️.rs): `a_state_without_a_proof_after_a_completed_refold_is_proven_again_and_never_refolded_a_third_time` replaces `a_difference_right_after_a_completed_refold_is_a_finding_never_a_third_refold` (old behaviour: no proof, finding).

## Verified by
Read only: attest.json, status verb, code reading. NOT compiled, NOT run: the machine already has three cargo runs (ps), so I started none (limit three). The two Rust edits are small but unverified; the test needs `repo cargo ... test -p semio-framework-replica-engine --test scenarios` (the proof tests).

## Not done
- m15 not lifted, not restarted. After the install (daemon with this fix) one `restart-replica` on g1-m15 makes the open run the proof (a few minutes, the same cost the other workers paid); then `lift-check.py` should show basis journal. If the proof names more than 20000 lost rows or cannot name them, the finding stays and the reason in attest tells it.
- No TS twin: the TS replica has no ledger finding (grep).

## Files
- R/⚙️engine/🧾️proof/🦀️.rs
- R/⚙️engine/🧪️tests/🦀️.rs
