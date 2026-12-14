# MDG: why the server manifest digest differs from the workers at equal rows (13 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree, R = M/🔁️replica

## Answers
1. **Why do the digests differ at equal rows?** The manifest is not the plain fold of the journals. `Replica::fold` (R/⚙️engine/🦀️.rs) drops events by local verdicts before they reach the manifest: `refuse_retired_puts` (retired origin), `hold_stale_publisher`/`partition_held` (publish floor, holds puts on a tombstone, deletes, links), `hold_stale_puts` (stale put over a delete or head), `quarantine_incoming` (delete bursts), `lineage::admit`. Each verdict depends on this machine's history (when it read the event, which retirement or publish level it saw then). Digest = xor of `mix(path)` over live shared rows (R/🧾️manifest-proof/🧮️digest/🦀️.rs); a held delete or a held put on a tombstone changes the live set. Evidence on g1-server (read only): `.cache/f/held-stale.jsonl` holds 133,832 audited drops (m08 28k git, m14 21k, m15 35k, m05 21k publish-held, m03 702, m13 217, m14 118 ...; 8 + 1 held deletes). Folding the server's own 08:17 snapshot forward over the store journals to the attested cursors gives 352,963 live shared rows plain and 352,965 when the 251 held non-git events of held-stale.jsonl are left out: the verdicts alone move rows and digest. The server, the three retired workers (m01 m08 m14 m15) and the lifted workers (m03 m12 m17) form three digest classes because each class judged differently; `manifestHeads` also differs inside a class. My fold only approximates the Rust rules (18 rows of difference to the attested 352,978, ignore rules re-evaluated with git check-ignore), so the exact path sets of the three classes were not recovered; the mechanism is proven from the code and from the audit, not by a path-by-path diff of live manifests (those are not in the store).
2. **Correctness bug or reporting gap?** A reporting gap, with one real defect behind it: nothing attested the verdicts, so a legitimate divergence (a held delete) and a lost row (a real replica bug) looked identical in `manifestDigest`. No evidence of lost rows (proofs say basis journal, `manifestFinding` none, no `manifest-gap`). The fleet verdict (🩺️attest/🟦️.ts `valueOf` field `manifestDigest`, `headWarnings`) compared raw digests, so verdict-only divergence reads as drift.
3. **Where did `manifestExplained` go?** It was never gone, it is not the right instrument. The attester writes it only when non-empty (🩺️attest/🩺️attester/🦀️.rs); `judge_proof` clears it whenever a proof finds no path-set difference (R/⚙️engine/🧾️proof/🦀️.rs). It describes only the difference at the last proof (boot), counted per reason, with no digest to correct; every later fold-time verdict is invisible to it. Server and workers all passed their last proof, so none attests it. lift-check.py relied on it only in the message path.

## Done (product)
- New schema definition `Judged` (M/🩺️attest/🧬️schema/🔣️.json) and attestation field `manifestJudged` {missing, extra, digest}: live shared paths local verdicts keep out/in against the plain journal fold and the xor of their hashes. `manifestRows + missing - extra` and `manifestDigest xor digest` are equal on every replica at equal cursors.
- Rust: `Judged`/`Judgement` in R/🧾️manifest-proof/🧮️digest/🦀️.rs (newest dropped event per path, judged against the manifest head at attest time, `.git/objects` and index realm never count); `Replica.judged` fed at every drop site (refuse_retired_puts, note_held, partition_held, lineage refusals, gate quarantine via `Gate::take_quarantined`), cleared on refold, seeded from the proof naming (missing journal heads and extra rows, so a restart does not lose it); `Replica::manifest_judgement`; attested through fleet snapshot (R/🏃️daemon/🛡️fleet/🦀️.rs) and attester (`manifest_judged`, always written next to the digest).
- TypeScript: `manifestFoldV1` and `manifestJudged` types in M/🩺️attest/🟦️.ts; fleet verdict `valueOf(manifestDigest)` and the `manifest-heads` grouping now compare the fold values, so verdict-only differences are no drift.
- lift-check.py (ticket): exact rule when both sides attest `manifestJudged` (fold equal), the loosened peer rule of LIFT2 stays only as fallback for daemons that do not attest it yet (backup lift-check.py.bak1630).

## Tests
- Language-agnostic vectors: R/⚙️engine/🧪️tests/🧫️fixtures/⚖️judged.json (8 cases) with an independent standard-library oracle R/⚙️engine/🧪️tests/⚖️judged.py; Rust test `the_verdicts_of_a_replica_taken_back_give_the_plain_fold_of_the_journals_at_equal_cursors` in R/⚙️engine/🧪️tests/🦀️.rs reads the fixture and checks rows, digest, missing, extra, judged digest and the corrected fold.
- TS: M/🩺️attest/🧪️tests/🟦️.ts new test (verdict-only difference is no `manifestDigest` difference; schema validates the field).

## Verified by
- `python3 -I .../⚖️judged.py`: 8 cases, 0 mismatches (oracle asserts rows+missing-extra and digest^judged equal the plain fold for every case).
- `repo test-file` attest 🧪️tests/🟦️.ts: 178 pass, 0 fail (new test included; run before the last Rust-only edits).
- `repo typecheck` of the attest files: 3 errors, none in my lines (attest tests lines 328 and 1333 and fleet-status tests line 83 belong to other lanes); no error in M/🩺️attest/🟦️.ts or in the new test.

## Not done / not run
- No cargo (FLIGHT 75 started, no LANDED): all Rust edits and the Rust test are WRITTEN BUT NOT COMPILED OR RUN. Compile risk points: `pass.table.get(&mix(path))` pattern `Some((hlc_text, false))`, `Gate` new private field (derive Default), attester/fleet/test Snapshot literals gained `manifest_judged`. The next flight must `cargo check` replica-engine, replica-daemon, attest with tests first.
- The daemon only attests `manifestJudged` after the install; until then lift-check uses its fallback. Workers must run the new daemon too (each attests its own).
- Not proven path by path which paths the three classes differ on (see answer 1).
- Memory: `Judged` keeps one entry per dropped path since boot (about 100k on the server); bounded by the number of held paths, not pruned.

## Files (INSTALL REQUEST MDG)
- M/🩺️attest/🧬️schema/🔣️.json, M/🩺️attest/🟦️.ts, M/🩺️attest/🩺️attester/🦀️.rs, M/🩺️attest/🧪️tests/🦀️.rs, M/🩺️attest/🧪️tests/🟦️.ts
- R/🧾️manifest-proof/🧮️digest/🦀️.rs, R/⚙️engine/🦀️.rs, R/⚙️engine/🧾️proof/🦀️.rs, R/⚙️engine/🧯️gate/🦀️.rs, R/🏃️daemon/🛡️fleet/🦀️.rs
- R/⚙️engine/🧪️tests/🦀️.rs, R/⚙️engine/🧪️tests/🧫️fixtures/⚖️judged.json, R/⚙️engine/🧪️tests/⚖️judged.py
- ticket: lift-check.py (+ .bak1630)
