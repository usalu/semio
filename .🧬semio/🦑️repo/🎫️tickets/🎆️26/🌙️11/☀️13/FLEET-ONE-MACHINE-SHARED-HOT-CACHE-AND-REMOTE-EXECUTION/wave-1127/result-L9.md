# L9 replica per-path intent leases + guarded writes (wave 1201)

Status: STARTED. Stage /Users/ueli/semio-wave-sp/1201/L9/stage (never live).
Plan: new replica module `🔖️guarded-write` (intent leases beside the H278 claims store, guarded write with preimage check, typed bilingual conflict, Python oracle conflict table) + `intent` / `guarded-write` replica verbs in ⌨️command. replica/🟦️.ts untouched.
- step 1: read H390/H382, claims store (file-claims, 2 h TTL, first-claimer wins) => intents are a sibling `intents` folder with a 120 s lease, advisory, many holders.
- step 2: staged module (schema, main, files ports, command) + ⌨️command routes + error.syntax text; next fixture+oracle+tests, tsc
- step 3: fixture (43 vectors) + Python oracle agree; tests written; next: ov overlay, tsc, bun test
- step 4: new tests 15 pass in overlay; next tsc + neighbours
- step 5: DONE. tsc (5 files: module, files ports, command, tests, replica ⌨️command) clean, 30 tests pass in one process (guarded-write 15, conflicts, claims, operator). Stage: /Users/ueli/semio-wave-sp/1201/L9/stage (10 files: 7 new in 🔖️guarded-write, modified replica ⌨️command/🟦️.ts, 📖️texts/🔣️.json, shared-worktree README.md; bases recorded). READY written, queued as `L9` in H403/queue.txt.

Design: intents = events beside claims (`intents/`, same per-origin store folders, advisory, many holders, 120 s lease, `wrote` renews); guarded-write = preimage sha256|absent, lock dir below .cache/f/guard, judge, temp file in .cache/f/guard, re-read before rename, up to 3 fresh judgements; outcomes applied | already-applied | conflict(changed|removed|created|pending) with writer(exact|recent|intent) | refused(typed). Edits need old text exactly once; no merge.
Not verified: windows locks, microsecond window between last re-read and rename (H390 ledger still records), no hook calls the verbs yet, non-guarded editors stay last-writer-wins.
