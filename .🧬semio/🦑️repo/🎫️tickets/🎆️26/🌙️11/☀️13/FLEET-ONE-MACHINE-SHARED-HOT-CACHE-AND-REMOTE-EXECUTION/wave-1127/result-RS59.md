not ready to prove on the chain: all four restages are queued and the precheck prints OK for each and for every successor, but the `repo stage chain` / tsc proof did not run (no proof slot for 25 min).

# RS59 (12/05): CL2, H445A0n, L9d, SC1s3 restaged on live

- CL2 -> CL2b: `🏃️run` hand-merged. The stage drops `case` from the cargo preparation budget and funds the case child without it. Live added `CARGO_PREPARATION_CEILING_FACTOR_V1` on the cargo preparation. Both kept. FX1d `after` renamed. The invocation file is a chain base (earlier stage), left as is.
- H445A0n -> H445A0o (dir 1205/RS38/H445A0j): `📏️capacity`, `🧬️schema` and `🚦️ready` word-merged onto live.
  - capacity: live now formats sizes with `size()` (MiB/GiB). The stage's `gib` helper was dropped and its wait line uses `size()`. The catalog key `waiting` becomes `short` (en and de) with the typed wait line.
  - ready: live's `readyCapacityWaitingV1` and `holderWaitPatterns` are replaced by the stage's `readyWaitDeadlineV1` and `holderWaitKinds`.
  - Every `after` naming H445A0n was rewritten (23 edits in `queue.txt`: H445A1e, H445Bd, L5c, A1k, J1c, N2f, L9e, A2f, W3e, MM1a4, MM1c-b5, HR2a, JH2b7, MM1g-a5, MM1g-b4, FX4b, FX13a, FX17, ...). The `after` arrays in the stage.json of FX13a and FX17 were rewritten too.
- L9d -> L9e: the `⌨️command` conflict was a real one. Live added a verb to the Operation union. The stage's `intent` and `guarded-write` verbs are merged next to it. stage.json id is the long `stage-L9-...` name, so only the queue id changed.
- SC1s3 -> SC1s3b: `🍞️bun` word-merge left one real hunk. The typed `changedFile(why,path,live,facts)` refusal fields are kept, and live's `writerAlive`/`writer`/`source` message suffix is kept.
- In-flight at the edit: TG1 and B094316 only; none of mine.
- Precheck (14:50 run, `queue.txt 300`): OK for CL2b, FX1d, H445A0o, H445A1e, H445Bd, L5c, A1k, J1c, N2f, L9e, A2f, W3e, MM1a4, SC1s3b, HR2a, FX4b, FX13a and FX17.
- Still flagged in that run, not mine: MM1c-b5 (`🎟️admission`), JH2b7 (`📏️decision`), MM1g-a5 and MM1g-b4 (chain), MM1e8, MM1c-a6 (`📏️decision`). Live's decision and admission files moved under RS53's chain.

## Not proven
- Boot overlay (`boot-RS59`, ST1 stage) was queued through `proof-slot.sh`, but the 4 slots stayed busy for 25 min. I killed my waiting pid, so no overlay exists and nothing needs deleting.
- The restaged merges are word-level and hand-checked by diff, not type-checked or run. Please run `repo stage chain H445A0o`, `repo stage typecheck` and the capacity/ready/test-file tests once a slot is free.
