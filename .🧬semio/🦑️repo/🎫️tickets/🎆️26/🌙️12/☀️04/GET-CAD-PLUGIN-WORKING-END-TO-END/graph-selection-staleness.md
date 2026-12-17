# Sealed project-graph selection reused after a member project.json changed

## Root cause (localised, not reproduced end to end)
- `readSealedSelectedGraphV1` (`🕸️graph/📥️load/🟦️.ts`) serves a selected scope from the newest sealed generation through `readSealedSelectionV1` (`🕸️graph/🔭️sealed-selection/🟦️.ts`).
- That validation compared only the selection, the roots' places in the owner registry, a second registry reading and the task prerequisites. No source observation of any member project took part. A member `project.json` edited after the seal therefore could not refuse the read, and the sealed closure (615 projects, sealed 16:12) was served as the plan graph. The nx plugin then projected it into `project-graph.json` (17:06), without `dependsOn: ["semio-os-infinite:fonts"]`.
- Evidence checked: `selected/8a7e3a52...json` holds `os-hub-ts:test-authenticated-cad` with the 7 generator deps only. Its authority receipt records the old `file` fact for the edited manifest (sha256 `97be5763...`, now `fcf710b6...`). The run `20261214T160315997Z-60181` logged `graph: plan answered and verified` after a 13 s plan phase, so no re-read happened.
- Not isolated: which inner hop of the generation refresh (`refreshClosure` -> `refresh({only})` plan, journal vouch) declared the closure clean. The current journal epoch (`1bfa3017...`) differs from the attestation epoch (`0ccd61d5...`), so the original journal state can no longer be replayed. The fix below does not depend on that hop.

## Fix
- `🔭️sealed-selection/🟦️.ts`: new required port `sources(graph)` returns `{sealedAt, members:[{project, changedAt}]}`. The read now refuses with `source-unproven` (no observation time) or `source-changed` (a member manifest changed at or after the seal start, or cannot be observed) before the prerequisite walk. Texts en and de in `🧬️schema/🔣️.json`.
- `🕰️generations/🔌️load/🟨️.mjs` (+ `.d.mts`): `GenerationLoadStatsV1` gains `observedAtMs` (the verified stamp of the sealed pointer).
- `📥️load/🟦️.ts`: `memberSourcesV1` stats every member manifest (later of mtime and ctime) from the owner registry; `readSealedSelectedGraphV1` passes `stats.observedAtMs` and the members. A refusal returns `undefined`, so the ordinary path reselects and rebuilds.
- Conservative by design: a generation without a verified stamp, or any manifest touched after the stamp, falls back to the ordinary path (slower, never stale).

## Tests
- `🔭️sealed-selection/🧪️tests/🔣️.json` (+ `🐍️.py` oracle, `🟦️.ts`): 5 new cases (member edited after the seal, at the seal instant, just before the seal, unobservable manifest, no observation time) and one test that the walk is never called on a refusal. Bun: 5 pass, 0 fail, Python oracle agrees.
- `🕰️generations/🔌️load/🧪️tests/🟦️.ts`: stats key list updated (`observedAtMs`).
- Failing-first order was not demonstrated in the runner (no git stash allowed); the new cases fail against the previous validation by construction, since it had no `sources` port.
- Not covered: an end-to-end test that the published nx `project-graph.json` carries the new `dependsOn` (needs a full graph read, held back during the acceptance run). The refusal makes the ordinary reselect path run; verify with one `repo graph --graph-policy fresh` after the acceptance run.

## Unrelated failures seen (pre-existing, not touched)
- `🧪️tests/🔓️sealed-reuse` (2 order laws) and `🧪️tests/🔪️slice-read` (1): source-text laws that no longer match `📥️load/🟦️.ts`.
- `🕰️generations/🔌️load/🧪️tests`: 3 failures (bilingual texts, stale text, stamps law).
