# RS2 restage (12/04)

Old id to new id, all edited in `T/🧰️scripts/H403/queue.txt` (after columns rewritten, including G1, A1, L5, J1 text only; no in-flight stage touched). Proof: fresh overlay `~/.l/3f08/boot-RS2` (deleted), touched tests with `SEMIO_TEST_ARTIFACT_DIR` and `SEMIO_TEST_PYTHON_BINARY`, stage-restricted tsc, live baseline run of the same files for comparison.

- H444c -> H444d: restaged on live. Overlaps queued L9c (replica `command`, shared-worktree README): whichever lands first makes the other stale.
- H445A0c -> H445A0d: restaged, conflicts hand-resolved, typed waits kept, law texts reworded (resident schema, land, host-capacity, scheduler, fleet-status), `queue-progress` test updated to "queued". Overlaps earlier queued U6c, R7d, W1c, H419u, GI1, L9c on texts/land/schema paths (not chain-dependent).
- H445A1b -> H445A1c: chain-dependent on H445A0d, bases = A0d tree files.
- H445B -> H445Bb: chain-dependent on A0d/A1c. Law fixtures regenerated for current live: still-ceiling of host-capacity schema dropped, code ceilings for 4 identifier-only files, untyped-wait ceilings for 13 live files, `nx/pipe-linger` schema reworded (new base).
- H461 -> H461b: chain-dependent on A0d (and H447 new files). Storage-gate source merged on the typed-wait text; tests = A0d tests plus H461's two grow tests; added host-capacity `blockers` test (`includes` instead of `endsWith`) because H461 appends the grow-or-wait line to the grant wait.
- H469 -> H469b: reduced to the land-only `catalogs` gate; dropped the edit-health lane test block (live adapters no longer export `editOutcomeOfCatalogV1`).
- A2 -> A2b: component-pass rebased onto H461b tree (chain rule); other paths base = live.
- X1 -> X1b: restaged on live, clean.
- M2 -> M2b: base refreshed (`script-inputs` mjs). NOT PROVEN: `pending-save` test is red in the overlay (1 of 1 owner cache retained); M2's own proof used a preload plugin. Needs M2's owner before it lands.
- G1, A1, A1R untouched. A1 holds bases of the old A0c tree and scheduler/schema/host-capacity files: it will be stale against A0d and must be restaged after N2.

## Proof summary
- Overlay tests: all touched files; failures that remain also fail on the live baseline (warden fixture, units, streaming admission, gate laws, growth ledger, fairness, jsonschema, timeouts under load) or are load timeouts (land, gate-queue).
- Only red proofs that are not baseline: H447 files (not mine) break H445Bb's laws: `grow-or-wait` schema words "waits for room" in prose (2 messages) and `grow-or-wait/gates` has 1 untyped wait loop. H447 must be reworded before it lands after B.
- tsc: remaining errors are in code not changed by the stages (sidecar ready `drainGate`, resident test line 118, attest tests), same as live.
