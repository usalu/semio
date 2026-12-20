# Promotion, import and tools blockers, round 9

All paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` unless noted.

## 1. g1-m08-77 "No coherent authenticated partition group is available" (233x, 5 origins)

Root cause (code side): the message is the generic refusal of `acquirePartitionGroupV1` (`🏛️sealed/🔀️partition/📌️retention/🟦️.ts`). A group is incoherent when two member captures disagree on a shared file, directory or listing (`partitionUnusableV1`: `trees-incoherent`), or a member lacks receipt, snapshot or loader. The fallback only picks stored groups of the same door whose kernels cover or are a subset of the requested ones. On a cold or lagging worker (m08: stale replica copy of the cargo admission module, so the promotion of the `dependencies` kernel fails with a missing export) the store holds no group at all, so nothing can be chosen. Two code defects made this worse:
- the refusal named nothing (no door, no member, no path), so five origins looked like one opaque fault;
- the trampoline ended such a start with exit 1 unless it was a stage or `current` command. A bootstrap-driven command (the native stage has no stage marker) therefore counted as a failed stage although nothing ran.

Fix:
- New typed refusal `sealed.no-usable-partition-group-named` (EN and DE, replaces the old key): door, number of examined groups, unusable members as `<kind> <entry> (<path>)`, `-` when no group exists. Built by `partitionRefusalFactsV1` (candidate plus every stored current and earlier group of the door, deduplicated, at most 8 members).
- `🏛️sealed/🚦️trampoline/🟦️.ts`: a start whose promotion failed (`!promotionAccepted`) and that finds no group prints the "group unserved" notice plus the typed refusal and ends with exit 75 (nothing ran, starts again), like stage and current commands.
- Not fixable in code: a worker whose replica copy is stale must still receive the files; the refusal and the promotion line now say which.

Tests: `🏛️sealed/🧪️tests/🔀️partition/🛟️fallback.ts` (cold store names zero groups; an incoherent candidate names `trees-incoherent kernel (shared)`), `🚨️refusal-text/🟦️.ts` (EN and DE with values), `🚦️trampoline/🟦️.ts` (new test: non-stage command, failed promotion, exit 75, both languages). Retention suite 10 pass, trampoline 25 pass, fallback 8 pass. The ready fault vectors quote the new text.

## 2. g1-m20-217 "live tree does not import: 31" (10x, 8 origins)

The reason of the sealed fallback was `31 | export function repoErrorV1(...)`: a line of the source excerpt that bun prints above the error. `readyFallbackReasonV1` picked the first row containing "error" case-insensitively, and the identifier `repoErrorV1` matched. The real error line (below the excerpt) was lost, so 8 workers reported one useless fault. The live tree imports cleanly on this machine now (probe of the sidecar entry and ready role: ok), so the import fault itself was a transient replica state.

Fix (schema first): `ready/🧬️schema/🔣️.json` `FallbackPolicy.reasonPattern` (word `error`, `\w+Error:`, export named, cannot find, not found, unexpected) and `excerptPattern` (`NN |` and caret rows); `ready/🪂️sealed-fallback/🟦️.ts` and the Python oracle `🐍️.py` skip excerpt rows. Two new vectors in `🧪️vectors.json`; test 8 pass.

## 3. g1-m02 tools stage and g1-m13-391 "<path> <path> failed (1)" (34x)

Same fault. The step is `🎓️teaching/.../🐍️python/🧱️native/🟦️.ts`; run here it passes only because the old verified micromamba was cached. Its log on m02 and m13 says `Digest mismatch for .../micromamba-osx-arm64: expected c547639f..., got ac648791... (same size)`. The GitHub release assets `micromamba-osx-arm64` and `micromamba-osx-64` of 2.10.0-0 were re-uploaded on 2026-12-18 22:27 (same size, new content; both ad-hoc signed, `--version` 2.10.0). The pins in `🧱️native/🔣️.json` were stale.

Fix: both pins updated to the current upstream digests (`ac648791...` arm64, `7145a006...` x64, checked against the GitHub asset digest and by download). Verified: the provisioner runs end to end here with a fresh micromamba and the whole package list (all conda packages verify), native test passes.

Reporter (`ready/📣️blocker-report`): the cause line was the opaque `Internal error: <bun> <script> failed (1)`. New schema list `opaquePatterns` (an internal error that only names executable, script and exit status); `readyBlockerCauseV1` and the Python oracle then take the nearest non-noise line before it (here the digest mismatch). Three new vectors (real m13 log, nothing before it, a real cause that merely ends in "failed (1)"); 15 tests pass. The summary of the real cause reads `Digest mismatch for https:/<path> expected sha256 (<n> bytes), got (<n> bytes)`.

## Resolved blockers

g1-m08-77, g1-m20-217, g1-m13-391 (resolve notes carry the cause). g1-m02 had no own id for the tools fault beyond the same family.

## Not done

Typecheck over the touched files was blocked by a concurrent edit (a missing `♻️restore` module in the caching budget tree), so the checks are the bun tests above.

## Files changed

Retention, trampoline, texts catalog, sealed tests, ready fallback and blocker-report schema, code, oracle and vectors, ready fault vectors, and the python native manifest, as listed in the final reply.
