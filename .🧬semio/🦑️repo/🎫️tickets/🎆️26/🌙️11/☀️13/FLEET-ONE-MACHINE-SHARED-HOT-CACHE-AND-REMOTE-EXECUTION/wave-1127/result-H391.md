ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H391/s1, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H391/s2, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H391/s3 (independent, any order; s3 typecheck note below)

# H391: fleet hygiene

## Findings per mechanism
1. Yield to release builds: not present. Readiness refresh ran its stage commands at class interactive; owner-pool warm-ups and spool uploads had no gate. **s1**: new shared module sidecar/⏸️release-yield (policy schema: automationClass background, releaseBuildClass interactive, patterns; judged by hostPriorityOrderV1, the H333 table; process list cached 5 s). Wired into the ready loop (refresh of a ready worker idles, stays ready, says why en/de; new refusal code release-build-running), owner pool (ownerPoolTargetV1: 0 children, reason yielding) and spool sweep (no upload worker started while yielding). Tests: Python oracle over a 15-row command table, table-order law, cache age, ready decision, pool target, real spool registry sweep. land check: all gates passed (8 files).
2. Image size: .cache/b images were already capped (budget imageCapV1 + elastic/pinned capacity, oversize retirement): no change. Gap was cas.dmg (128 GiB) and hot.dmg; per coordinator cas.dmg stays (60 GiB working set), hot volume dropped (removed by H336). **s2**: the store volume is the declared exception: schema fields exceedsImageCap + bilingual reason, test pins capacity > cap iff exempt. land check passed.
3. Tools outside disposable images: NOT DONE. Tools live in the 8 GiB .cache/b/t image (m/bun, go, python, nx, native ...); ~/.local/share/semio already holds a persistent store (jdk, launcher, repo). Moving the tool store out touches tooling.json, bootstrap tool activation and the tools partition policy; needs its own lane. Release build self-install not started.
4. Overlay cleanup: age-only before. **s3**: land overlay build leaves <base>.checkout (root, dev, ino) beside the base; the land-overlays writer removes the whole base (and record) when the root is gone or another directory and no live pid holds a <overlay>.lock; stray records removed; bases without record untouched. Tests: judgment table, atomic record, locks, orphan decision, real writer incl. dry run. land check: tests, suite-law, limits, debug-lines passed; typecheck failed with 1 error in a peer file (⚡️recovery/🧪️tests, expect<string|undefined>, edited 18:02), not in any staged file: live-red.

## Proof
repo land check via land-slot, SEMIO_LAND_CACHE=$HOME/.l-H391 (removed). Logs T/🗑️generated/H391/{s1b,s3b,s2b}.txt.

## Open
- Item 3 above. Other automation (cargo unit-cache uploader worker already running, fleet remote-cache uploads) not gated beyond the spool start.
- s3 typecheck gate red only through the peer live-red; land with the baseline excuse or after it is fixed.
