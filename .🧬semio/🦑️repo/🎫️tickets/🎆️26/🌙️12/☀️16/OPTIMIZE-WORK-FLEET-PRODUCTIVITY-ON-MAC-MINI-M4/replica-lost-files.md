# g1-m08 holds an older admission file and no resync heals it (2026-12-19)

## Symptom
g1-m08 cannot run any command: the live tree cannot be promoted because `…/🎟️admission/🟦️.ts` has no export `cargoProfileConfigurationV1`. The gate says `resync {rebaseline:false, resynced:true}`, lag 0.3 s, and `lost` lists 988 files.

## What `lost` means
`lost` is the retention folder `.cache/f/lost/<hlc>/<path>`: local bytes a replica replaced by a head (apply over a differing file, rebaseline compare, drift audit, sweep of local-only files) are parked there so nothing is destroyed. The 988 entries (`<hlc>-g1-*/Cargo.lock`, 844 KB each, 595 rounds, 146 MB) are old `Cargo.lock` copies replaced during earlier rebaselines. They are not conflict losers and they are not a divergence: they only say that m08 was replaced often. The list is no evidence about the admission file.

## Root cause (proven from the store)
Store journals for the path (`origins/*/segments`):

| hlc (ms) | origin | sha256 | bytes | base |
| --- | --- | --- | --- | --- |
| 1797349223392 | g1-m08 | 866ab33d | 6497 | none |
| 1797349253928.. | g1-m03/m12/m14/m15/m20/server | 78c2f7e8 | 6230 | 866ab33d (reassert) |
| 1797459845524 | g1-m08 | 076953a8 | 7154 | 78c2f7e8 (reassert) |
| 1797508560576 | g1-m17 | 0c9e3658 | 6527 | 78c2f7e8 |

The fleet head is the g1-m17 put (0c9e3658, identical to this coordinator's file, line 50 exports `cargoProfileConfigurationV1`). The blob 076953a8 (m08's own put, 7154 B) has no `cargoProfileConfigurationV1`: that is what m08 holds.

m17 wrote on base 78c2f7e8, a content the head (m08's 076953a8) had replaced, and the head was 13.5 h older than the put. The stale-writer guard (`stale_writer_holds`, `hold_stale_puts`) of m08 holds such a put: not applied, audited in `.cache/f/held-stale.jsonl`, `judged.keep`. The guard is a verdict of one replica alone: it reads the local ring of recent contents. This coordinator and m07 did not hold the put (`manifestJudged` missing 0), m08 held it (`manifestJudged` missing 25, `manifestExplained` audited 25): 25 paths of m08 stay on an older head than the fleet.

Why nothing healed it:
- the apply queue is empty, the register row equals m08's own (held) head, the file equals the row;
- `rebaseline`/`compare_step` compares the disk with the manifest rows, i.e. with the held head, and only refolds-or-skips rows whose manifest hlc differs; a refold folds the journals again and holds again (the ring survives);
- the drift audit compares with the same manifest, so it matches; on m08 it is also barely running (`checked` 11 in 4 h, cycle never finished: it only works in idle turns);
- `proof` explains the 25 rows as `audited` (held-stale) and treats them as no disagreement (`manifestDigest ^ judged` equal).
It is not a StaleWriter publish of m08 over the head (m08 published nothing after 1797459845524 on that path) and not an ignore/refusal entry.

I could not read m08's bytes (the gate has no shell); they are inferred from the store: its head is m08's own put 076953a8 (7154 B, no export), consistent with the error.

## Fix
Schema first (`🎣️tiers/🧬️schema/🔣️.json`): `DriftAuditPolicy.holdReleaseSeconds` 21600 (6 h), new case `StaleHoldReleaseCase` (release when rebaselining or the held put is at least `releaseSeconds` old, else keep), fixture `staleHoldReleases` (6 vectors), Rust `stale_hold_release_verdict`, TS `staleHoldReleaseVerdictV1`, Python oracle.

Engine:
- `⚙️engine/🔭️drift/🦀️.rs`: `remember_hold` / `release_stale_holds` and a checkpoint `.cache/f/boot/stale-holds.json` (newest held put per path, survives restarts). `release_stale_holds` adopts the held puts (`adopt`: fold without the stale verdicts, the head moves, the path is queued, local bytes go under `lost/`) when the verdict says release and the blob exists; superseded holds are forgotten. The idle drift step calls it with `rebaselining=false` (adopts after 6 h), reports `held` puts as `holding` and the adopted total as `releasedTotal` in the attestation `driftAudit`.
- `⚙️engine/🦀️.rs`: `note_held` records the hold; `compare_step` (receive-only restart) calls `release_stale_holds(true)` once the manifest is settled, so a rebaseline takes the fleet head for every held path; `admit` does not hold stale puts while the replica is receive-only or a rebaseline marker exists.
- `⚙️engine/🧾️proof/🦀️.rs`: the proof that explains the audited rows records them as holds, so a process that restarted without the in-memory ring still knows what it held.
- Daemon: `daemon.drift.released` notice (EN/DE).
- Attest schema + TS type: optional `holding`, `releasedTotal` in `driftAudit` (EN/DE description).

## Operational step for m08
None is possible now: no gate verb can change the verdict, and the native daemon on m08 runs the old code. After the new native image is rolled out (digest changes), run `rebaseline` on g1-m08 once: the compare adopts the 25 held heads (admission file included) at once; without it the idle drift audit adopts them after 6 h. I did not touch the source file to force a new put (would move the head for every machine).

## Tests
- Tiers: `cargo test -p semio-framework-replica-tiers --locked` 29 passed; `bun test` 481 pass, 0 fail; Python oracle (numpy/jsonschema) 227 vectors, 0 mismatches.
- Engine: new scenario `a_put_the_stale_writer_guard_holds_is_adopted_by_an_idle_replica_after_the_release_time_and_at_once_by_a_receive_only_restart` (fresh hold waits, hold survives a restart, adopted after 6 h, adopted at once with `rebaselining`); whole scenario suite 179 passed, 0 failed (11 ignored).
- Attest: 24 passed. Daemon: compiled, tests run were green but the run hit the 270 s limit before the summary line (load ~100).

## Follow-up: divergence that predates the recorded holds (2026-12-19, 09:40)
m08 ran the first fix and a `rebaseline`, still failed: no `stale-holds.json`, `holding` 0. Also, my reading of `manifestJudged` missing 25 was too coarse: `missing` counts paths the manifest lacks or holds as deleted; an older but live head (the admission file) is in neither `missing` nor `extra`, and the proof compared live path sets only, so the divergence was invisible to every check.

Fix (no reliance on recorded holds):
- `🧾️proof/🦀️.rs` `judge_proof`: besides `missing`/`extra` it now names `behind` paths, live in the manifest whose newest journal event (the proof table) wins over the manifest hlc. They are named like `missing` ones and go through `explain_difference`: audited puts are recorded as holds, every other behind path counts as lost and the journal head is put into the manifest and queued (the existing `manifest-gap` repair). The proof ends clean only when all three sets are empty.
- `⚙️engine/🦀️.rs` `compare_step`: a receive-only restart first proves the manifest heads against the journals (`prove_heads`, driven by `proof_step` inside the compare, so it needs no extra caller), waits for it, then releases recorded holds (`release_stale_holds(true)`), then compares rows. So a rebaseline takes the journal head of every path, whatever made the manifest older.
- Test `a_receive_only_restart_takes_the_journal_head_of_a_path_whose_manifest_head_is_older_although_no_hold_was_recorded` (manifest row set back to an older put, no holds file): passes. Whole engine scenario suite: 180 passed, 0 failed, 11 ignored (earlier two compare tests needed the proof to run inside `compare_step`; fixed).
- `repo run repo-mcp:install` finished ok (exit 0): generation b427daa65cc1 of darwin-arm64 published, native binary 0db1c81b5fd5 for the fleet (sources 372c89732658). Promotion on m08 is automatic after about 30 min; then run `rebaseline` on g1-m08 (the compare will prove against the journals first, so expect it to take longer than before).

## Follow-up: g1-m21 rebaseline never finishes (2026-12-19, 13:40)
Evidence (gate `status`/`log`, store `origins/g1-m21`): beat step `refresh-fold` with `idle`, turns still counting (216k), `resync {rebaseline:true, resynced:false}`, attest `sync:false`, `manifestExplained audited 106`, loop turns of 15-40 s (publish 5-13 s, follow 5-33 s), 8 applied changes per turn (normal fleet traffic) and a daemon hand-over to another native image at 12:36 UTC. `refresh-fold` is only the last `at()` marker the refresh sets, so it names the fold, not a stuck loop.

Causes found in the code of the previous follow-up:
1. The proof that names paths behind the journals sent every such path that no audit explained to `lost`, and `needs_refold(lost.len())` refolds the whole manifest above one thousandth of the rows (at least 1). m21, a machine well behind, has far more behind paths than that: it refolds all 23 journals from segment 0 (what `refresh-fold` shows), `manifest_settled()` is false for the whole refold and the compare waits. Rows that are live in the manifest are no gap: they can be adopted one by one. Fix: `explain_difference` counts only rows the manifest lacks or holds deleted (`gap`) towards a refold; behind rows are put into the manifest and queued singly.
2. The compare waited for the proof without a bound, and the proof is not persisted as done across daemon restarts (m21 got a second native image at 12:36). Fix: schema `DriftAuditPolicy.proofSeconds` 900; a proof (or its snapshot seed) that is not finished 15 min after the compare started it is dropped and the compare goes on (rows are compared against the manifest as before).
Not changed: the row compare still hashes every file whose size equals the head (no stamp shortcut as the drift audit has); on a loaded machine with 25 s turns and half a slice per turn that is slow but bounded and checkpointed.

Test: `a_receive_only_restart_adopts_many_older_heads_singly_and_never_refolds_the_manifest` (12 paths behind, asserts no refold and every head adopted). Engine scenarios 181 passed, 0 failed, 11 ignored; tiers 29 passed. The proof time bound has no unit test (the proof of a test store ends at once). Published with `repo-mcp:install`.

## Follow-up: disk older than the manifest head on g1-m08 / g1-m06 (2026-12-19, 14:30)
Both rebaselined on the behind-path build and still fail on the old admission bytes. I cannot read their disks (gate verbs only), so this is inferred from the code: the row compare, the drift audit and the publish-time restore all spare a file that counts as a local edit (`edited_after_rebaseline`: mtime after the marker, or after the row stamp while the row is the head; drift audit: `pending`/`kept_edits`/`recent` within 15 min). Older bytes that were written to the disk after the row (a restore, a git or tool write, the earlier stale head) pass that test, are kept as an "edit" and, unpublishable (stale-writer guard), stay for ever. The compare already hashes every row whose manifest hlc equals the row, so a hash mismatch alone was never the gap; the exemption was.

Fix: a file whose hash is an older content of its path that the ring remembers (and not the head) is a stale copy, never an edit. `is_stale_copy`/`ring_remembers` (`🔭️drift/🦀️.rs`) are used by: the rebaseline row compare, `reapply_kept_rows`, the publish-time rebaseline restore, and the drift audit (verdict `drift` at once, no quiet time, no `pending`). The head is applied by the existing restore mechanism and the stale bytes go under `lost/`. A genuine new edit is still kept.
Limit: the ring is bounded and local; an older content it no longer remembers is still judged by the old rules.

Test `a_file_holding_an_older_content_of_its_path_is_restored_by_the_drift_audit_and_the_rebaseline_although_it_is_newer_than_the_row`. Engine scenarios 182 passed, 0 failed, 11 ignored. Published with `repo-mcp:install`; machines pick it up by promotion (about 30 min), then `rebaseline` g1-m08, g1-m06 (and g1-m21: see the previous section). Not yet verified on the machines.

## Follow-up: ordered rebaseline converges to the store (2026-12-19, 18:40)
g1-m06 (native fffd2925d0a2, rebaselined 14:18, `resynced:true`, queue 0, `unappliable` 0, `lost` 78) still held two stale files the ring did not remember. `lost` is the parking folder (78 files, 30 MB: older `Cargo.lock`, `build-owners.json`, `.lost.json`/`🟦️.ts` pairs); it does not count unapplied paths (attest `unappliable` count 0, `queue` 0), so a rebaseline leaves nothing unapplied. Attest also shows `manifestExplained audited 946` and no `driftAudit` on m06.

Rule implemented (`⚙️engine/🦀️.rs` `edited_after_marker`): when the marker was written by a caller (`by` is a string other than `lift` or `join`, i.e. the `rebaseline` directive, a guard, an order), a file is an edit only when its mtime is at or after the marker; the row-stamp clause (`applied`) is dropped, so a differing file written before the marker takes the head whatever the ring or the row stamp says and its bytes go under `lost/` (existing `keep_lost`, one row each). A marker with `lift` or `join` (or none) keeps the old rule (edits of a retired origin, a joiner's own work). Outside a rebaseline the ring-based stale-copy rule of the previous section stays.

Test `an_ordered_rebaseline_sets_back_every_differing_file_written_before_the_marker_and_keeps_one_written_after_it` (two unknown stale files with mtime after the row and before the marker are set back with their bytes in `lost/`, a file written after the marker stays). Engine scenarios 187 passed, 0 failed, 11 ignored; tiers 29 passed. Engine authored source (without tests and packages) 246 798 bytes, under 262 144.

Publish: NOT done. `repo run repo-mcp:install` failed twice: (1) a capacity timeout (`repo_dispatch` memory wait, load 70), (2) after 2509 s with `Counting compiler input .../semio-framework-repo-mcp/.../build-patterns.rs would exceed the source limit for crate semio-framework-repo-mcp (28/32 files, 655494/655360 bytes)`: the generated `build-patterns.rs` of the repo-mcp crate (from `🔌️mcp/🖼️assets/🏗️build-surface.json`, changed today by someone else) is 134 bytes over the 640 KiB crate limit. That is outside the replica crates; the build-surface asset or the crate needs trimming or splitting, then `repo-mcp:install` has to be run again. Verification on g1-m06 (promotion, `rebaseline`, readiness no longer naming the two files) is therefore open.

## Follow-up: the stale files return on g1-m06 after a good rebaseline (2026-12-19, 21:50)
Evidence (gate status/log, store `origins/g1-m06`): the store holds no newer event for either path (head is still the g1-m17 put), so the bytes came from the replica itself. At 21:05 m06 showed `manifestJudged` all zero, `manifestExplained` null, `queue.checkout/incoming` 821 and `rebaseline:true`: the manifest had been refolded (judged memory empty) and the register was re-applying; the service log has repeated `resumed (gap)/(work)` restarts at 19:17-19:49, `lost` grew from 78 to 140 files. Candidates 1 (restore from `lost/`: `undo` only restores deletes), 3 (drift audit: `driftAudit` is absent on m06) and 4 (promotion source: it reads the live tree, the readiness logs name the live paths) are not supported by the evidence; candidate 2 is the cause, in a different form:

Root cause: the stale-writer guard (`hold_stale_puts`, ring of the local replica) is applied at every fold. After the good rebaseline the replica folded the journals again (refold: restart gaps, proof) while no marker was active; the ring still knew the base of the g1-m17 put (78c2f7e8) as an older content, so the put was held again, the manifest head fell back to the older put of g1-m08 (076953a8, no export) and the apply wrote those bytes from the store. Every later refold, restart gap or cold seed repeats this; the rebaseline fix only bypassed the guard while the marker existed and adopted holds recorded at that time.

Fix (`⚙️engine/🦀️.rs` `hold_stale_puts`, schema `holdReleaseSeconds`): a put whose own hlc is older than `holdReleaseSeconds` (6 h) is never held at fold time (`stale_hold_release_verdict`), so a refold, restart or seed reproduces the head the fleet applied; a fresh put on a superseded base is still held, audited, recorded and adopted after 6 h by the idle drift audit (or at once by a rebaseline). The guard keeps its job (the first hours after a stale write) and can no longer pin a replica on an older head for ever.

Tests: `a_stale_base_put_older_than_the_release_time_is_folded_as_the_head_by_a_refold_and_a_fresh_one_is_held` (new); the bounded-compare test was made independent of the proof phase (the first compare call may spend its turn on the proof). Engine scenarios 188 passed, 0 failed, 11 ignored (earlier run of the same suite: 187 + the new one). A broken `Cargo.lock` (two entries of `semio-framework-job-context-ledger`, the stale one with 25 dependencies, left by another change) blocked `--locked` for 25 minutes; I removed the stale duplicate block (the one that does not match the crate's Cargo.toml) so the tests could run.

Publish: `repo run repo-mcp:install` finished ok (exit 0). Promotion to m06 is automatic; verification on m06 (run `rebaseline`, then watch readiness for several hours across a refold) is still open on my side.
