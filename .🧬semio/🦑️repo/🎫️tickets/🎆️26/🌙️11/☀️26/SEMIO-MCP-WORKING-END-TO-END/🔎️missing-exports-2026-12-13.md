# Missing exports, 2026-12-13

## Changed files (backups in `🗑️generated/flight67-backup/missing-exports/`: `image.ts`, `storage.mjs`)
- `🧰️framework/…/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
- `🧰️framework/…/🏗️build/📥️inputs/💾️storage/🟨️.mjs` and `🟨️.d.mts`

## traceOptionalPublicationV1
Appends one closed row (`version`, `at`, `pid` plus the given row) to `<store.root>/optional-trace.jsonl`; renames the file to `.1` past 1 MiB; swallows every error (an absent root does not throw). Not yet called from the publication path (`decline` and success in `🟨️.mjs`); wiring it there is a follow-up.

## relocateIdleHomeLanesV1 (and what the placement tests also required)
The tests import more than the one export; these were also missing and are now implemented in the image module:
- `laneAsidePathV1`: aside directory `.relayout-<id>` beside the lane directory (the name the repository re-layout uses).
- `resumeLaneRelayoutV1`: aside present -> make or find the lane image, then move the files in (resumable `moveRelayoutTreeV1`): `completed`; no image possible -> files back into the lane directory: `restored`; no room -> `pending` (`relayout-space`). Bilingual progress via `lanePlacementTextV1`.
- `ensureLaneImageV1` now resumes an interrupted move first (pending -> `refused`), then runs the former body (`birthLaneImageV1`); a new birth is cut to the host room with `laneBirthCapacityV1` when the rule declares `hostFreeReservePercent`.
- `relocateIdleHomeLanesV1(root,ports,nowMs,{own,pressure,queuedWorkspaces,check,report,language,world})`: builds the lane facts, picks with `laneRelocationPickV1`, claims each lane (`lane-<id>`), moves its directory aside and resumes into its own image; returns the moved ids.
- `laneImagePortsV1` also finds the shard rule when the state lives in `SEMIO_MACHINE_STATE_DIRECTORY` (`<state>/b/r`), not only below `.cache/b/r`.

## Results
- placement tests: 12 pass, 0 fail.
- trace tests: 2 pass, 0 fail.
- `$BUN -e "await import('./…/📍️placement/🔌️real/🟦️.ts')"` loads cleanly.

## Open (not from this change)
- Image tests (`🧩️image/🧪️tests/🟦️.ts`): 23 pass, 2 fail, in the measured-lane sizing case (expects `host-free` refusal) and the `laneFullVerdictV1` at-cap case. Both are independent of the new code (the rule there has no `hostFreeReservePercent`, no aside exists).
- `real/🟦️.ts` calls `ensureLaneImageV1` with a 6th argument (`projectedBytes`) that the function does not accept or use; it is ignored at runtime and will fail a typecheck.
