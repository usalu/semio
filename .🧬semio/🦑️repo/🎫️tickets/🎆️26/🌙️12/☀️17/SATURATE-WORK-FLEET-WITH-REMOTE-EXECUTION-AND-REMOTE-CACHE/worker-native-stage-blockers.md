# Worker native-stage blockers (2026-12-17)

Paths relative to `🧰️framework/`. Status is from `repo fleet why-not-ready` at the end of this pass.

| Worker | Cause | Fix | Status |
|---|---|---|---|
| g1-m07, g1-m15 | `Tooling publication exceeded its memory reservation`. The promotion's reservation was a flat 2048 MB (`promotion.verify.stageMegabytes`). The promoting process walking about 547000 paths peaks near 4 GB, so the footprint guard stopped it at 2560 MB on every attempt. The reservation was never taught: `reserveRootCommandCapacityV1` has no learn hook, and the guard's cooperative abort is not a warden danger cancel. | (1) New policy default `promotion.verify.publicationMegabytes` = 5120 (schema, policy, type). (2) The guard reports its peak footprint and whether it stopped the run (`learn`); the promoter stores it with `recordHostOutcomeV1` under lineage `command/tooling-publication`. (3) New `hostOutgrownFixedMegabytesV1` makes the next reservation the largest stored peak plus the class margin, bounded by the fallback ceiling. One run is enough (the quantile path needs 3 samples). On this machine the learned reservation is already 4974/5124 MB. | m07 and m15 still show the old text until their next promotion runs the new code. m15 moved on to `repo:install failed (101)`, a cargo fallback problem outside this task. |
| g1-m14 | `unknown-key:nativeBuild.image-host-free-insufficient`. The catalog `📖️texts/🔣️.json` lacked 6 keys the code throws: `nativeBuild.image-host-free-insufficient`, `image-size-invalid`, `image-unmounted`, `image-stranded`, `wait.stage-stalled`, `wait.operation-queue-stalled`. | Added all six in en and de. The existing catalog test (every key the code names exists, placeholders in both languages) covers them. | The error is gone. m14 now reports `Ambiguous Native storage backing`, a different storage issue not handled here. The real host-free refusal (`needs X GiB free ... Free at least Y GiB`) can now be rendered. |
| g1-m17 | `Repository runtime registry handoff refused` is the launcher guard: the published launcher was built for another runtime pin. The existing verification rebuilds it, and m17 got past it. It now fails on `ENOENT lstat .cache/b/o/image.json`. | Not changed. Collect was requested but came back `cancelled` (worker busy). | Open: the `b/o` partition receipt is missing on m17, probably a partition reset in flight. Needs a look at the partition birth or retirement code. |
| g1-m02 | rustup `component list ... exited with status 1` | Not changed. | Reports ready now. |
| g1-m20, g1-m03, g1-m15 | `Existing lease database required`. `acquireExistingSharedResourceLeaseV1` threw a plain Error when no lease database existed yet. The compiler preflight is existing-only by design and called it on machines whose lease image had been attached but never written. | `ExistingResourceLeaseAbsentErrorV1` (typed, same message) is thrown by the reader and re-exported by the `📦️packages/🟦️typescript/🔒️leases` barrel. `preflightExistingRepositoryCompilerV1` treats it as "no custody published" and continues when not `required`; `requireExisting...` still refuses with `Existing Darwin compiler custody required`. The reader still never creates a database, and writers create it on first use. | m03 and m15 passed this error. m20 still shows reference c267f9ab and should clear after it runs the promoted code. |
| g1-m08, g1-m14, g1-m17 (disk) | m08 has 11 GB free, m17 about 23.6 GB. | `fleet collect` with unit-cache, content-store, ticket-output, overlays, leaked-processes and stale-daemon. m08 freed 977 MB of overlays. m14 freed 0 B (open tickets and young overlays kept). m17 was cancelled. `unit-cache` failed on m08 and m14 with `Native Cargo collection failed`. | Little space freed. |

## Tool mismatch found
The MCP `fleet_collect` accepts `leaked-images` and `cache-images`, but the sealed CLI accepts `build-outputs` and `repository-partitions` instead. The CLI refuses the first two, and the MCP refuses the other two. The two class lists need aligning. I did not touch it.

## Files
- `🔨️modules/🏃️process/📖️texts/🔣️.json`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts` (`hostOutgrownFixedMegabytesV1`)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎓️taught-command/🟦️.ts` and `🔣️.json` (6 `grown` cases)
- `🔨️modules/🏃️process/🔒️leases/🟦️.ts`
- `🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/{🔣️.json,🟦️.ts,🧬️schema/🔣️.json}`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/{🟦️.ts,🛡️memory.ts,🧪️tests/🟦️.ts,🧪️tests/memory.test.ts}`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/{📥️preflight.ts,📥️preflight.test.ts}`

## Tests run (green)
Capacity and memory (11), texts catalog and taught-command (4), compiler preflight (4). The sealed `🧪️tests` suite fails here for an unrelated reason: the folder `.🧬semio/.../GIS-PLUGIN-END-TO-END/🗑️generated` is missing.
