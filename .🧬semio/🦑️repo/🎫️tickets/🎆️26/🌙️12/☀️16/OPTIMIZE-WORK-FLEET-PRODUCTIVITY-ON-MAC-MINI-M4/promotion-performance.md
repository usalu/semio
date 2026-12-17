# Promotion performance (sealed implementation)

Host: M-series worker, load average 30-43 during all measurements (fleet is busy; numbers are wall clock, noisy).

## Root cause
1. 11 sealed entries (door + 10 kernels) each hold a ~4000-file / 55-58 MiB closure; a start/`SEMIO_REPO_SEAL=promote` promotes every one of them (capture, validate, canary boot, self-check commands, 58 MB write+fsync, 1.3 GiB peak RSS each).
2. Validation was O(whole closure) per promotion: `optionalModuleSpecifiersV1` ran a full JS tokenizer over every file containing the word "catch" (~4.2 s), schema and export checks decoded and scanned all files each round (~1.3 s), although only a handful of files changed.
3. The self-check `repo capacity status` (run through the candidate door for every door promotion) compared all 11 entry trees with the live tree (11 x 4000 lstat + re-hash of every file whose stat stamp moved, which on a replicated worker is every file): 10.7 s of the 12 s "load" step.
4. The trampoline chased door/kernel coherence up to 4 rounds while `elapsed < 90 s` for current commands: one 70-78 s promotion started a second one at 70 s, so `repo run repo-mcp:install` looped and never reached cargo.
5. Any half-written peer file (observed live: missing schema definition, missing export) blocks the candidate; `current` commands then refuse (exit 75). Not changed here (see follow-ups).

## Changes
- `🧮️task-model/🔎️module-references/🟦️.ts`: tokenizer only when a dynamic `import(` (or comment/escape after `import`) exists.
- `🏛️sealed/📤️promotion/🟦️.ts`: `affectedFilesOfSnapshotV1`; schema/export checks only for changed files and their importers when a proven snapshot exists.
- `🏛️sealed/🟦️.ts`: `sealedDriftSessionV1` + optional `session` of `sealedTreeDriftV1` (stat, hash, listing once per moment); used by status (`📊️status`) and the trampoline start verdicts.
- `🏛️sealed/🚦️trampoline/🟦️.ts`: `partitionRetryAllowedV1` counts the last round again (`lastAttemptMilliseconds`); a round expected to end after the bound is never started.
- Tests: optional-imports oracle cases (3 new), named-exports equivalence test (incremental == full), bounded-wait chase law.

## Timings (scripts `bench-components.ts`, `bench-drift.ts`, `profile-promotion.ts` in this folder)
| step | before | after |
|---|---|---|
| optional-import scan, all files | 4190 ms | 661 ms |
| export+schema check, 6 changed files | 1335 ms (full) | 32 ms (12 files) |
| drift of all 10 stored trees (status, self-check) | 14.1-18.2 s | 1.3-3.1 s |
| door promotion, warm, stage (profile) | 21.7-29.6 s (capture 1.8-2.8, validate 2.8-4.8, load+self-check 10-12) | not re-measurable end to end: peers' half-written files blocked every run; expected load step 12 s -> ~2 s |
| cold promotion, one entry | 26.7 s (validate 13 s) | validate ~5 s expected |
| peak RSS per promotion | 1.3-1.4 GiB | unchanged (parallelism is bounded by the capacity limiter another agent is adding under `🔁️promoter/🎟️capacity`) |

## Tests
named-exports 3/3 pass, optional.test.ts 2/2 pass (via repo test-file). bounded-wait could not load: a peer's in-flight edit (`repositoryPartitionReclaimRuleV1` missing in `⚡️caching/💾️storage/🔒️enforcement/📦️budget`).

## Follow-ups
- Per-file last-good fallback: when a few files are refused, build the candidate with their previously proven bytes so continuous edits cannot starve promotion (needs canary gating).
- Share one capture/validation across the 11 entries (they differ by <3% of files) instead of 11 full snapshots; content-address file blobs and hardlink/clonefile instead of 58 MB JSON-base64 per entry (also cuts the 1 GiB per-entry store).
- Transpile cache keyed by content hash in the loader (canary/self-check disable it).
- Background refresh waits up to 120 s for capacity then aborts ("Waiting for root command capacity was cancelled"): on a loaded worker it never runs; test-file also queued 300 s per file for capacity.

## Follow-up round: starvation, refresh capacity, install fallback
- Last-proven fallback (`🏛️sealed/📤️promotion/🛟️last-proven/🟦️.ts`, called from `resolveSealedImplementationV1` validate step): refused files (syntax, unresolved import, schema, export) fall back to their bytes in the current sealed snapshot (new-only files leave the closure); checks rerun to a fixed point (an old file that still fails holds the changed files it imports; a file importing a removed file is refused), then a minimisation pass un-holds every file that is consistent with the old bytes. Tried before the capture-retry loop, so continuous edits cannot starve promotion. Without a proven snapshot nothing changes. The candidate (text/digest) is recomputed and still goes through the load canary; held files keep their live stamp but proven sha in the receipt tree (new-only: marker sha), so the next edit of a held file or of anything it needs drifts the tree and re-promotes. One notice line `heldBack` (en/de) lists them. Not covered: a load-canary failure does not yet fall back per file (plan: bisect held set by load result).
- Background refresh: class `speculative` -> `batch` (`light.refreshClass`), and `promotion.verify.stageMegabytes` 2048 -> 1536 (measured peak per promotion 1.3-1.4 GiB; the promoter requires its grant >= this value), so the refresh is admitted on a loaded 16 GB host instead of waiting out the 120 s debounce.
- "requires its admitted generation": the door fallback (`🚦️trampoline/🛟️fallback/🟨️.mjs`) refused `repo run repo-mcp:install` / `repo:install` ("current" commands) when the live tree could not load. They now start the newest intact stored generation like any other command (pin and `SEMIO_REPO_SEAL=promote` still refuse). Observed live in this session: test-file ran via stored generation 87b80272b8ac while a peer export was missing.
- Tests: `🧪️tests/🛟️last-proven` (6 vectors + brute-force minimal hold-back oracle) 7/7; fallback door tests 10/10 (new: current-release command uses stored generation); background-refresh 1/1; named-exports 3/3. No end-to-end promotion test of the integrated path (needs a fixture store); only bun-build syntax check.
- Item 3 plan (not done): add a shared capture (one `captureNxAuthorizerSourcesV1` per promotion moment) feeding all 11 entries with per-entry file lists referencing content-addressed blobs `blobs/<sha256>` (hardlink/clonefile) instead of 11 x 58 MB JSON-base64; the loader reads rows lazily from blobs. Needs a loader format change, so it should land as its own ticket.

## Syntax errors of peers are held back at their last proven bytes (2026-12-17)

A peer's half-written file no longer blocks promotion for everyone. The capture (`captureNxAuthorizerSourcesV1`, option `proven`) substitutes the last proven bytes of the current sealed snapshot for a file whose import scan hits a syntax error, follows the imports of the proven bytes, and returns the live bytes as `held` (`nxAuthorizerCapturedHeldV1`). Promotion drops held paths from the moving-file check, emits the `heldBack` notice and `heldBackDiagnosticLinesV1` with the original `file:line:column`, and promotes the rest. A syntax error in a file without proven bytes (new file, no snapshot) still blocks as before; a memo is not written for a capture with held files. Tests: store tests (syntax held back staged, new-file syntax blocked, missing-export variant) and the language-agnostic `🧪️tests/🛟️last-proven/syntax-held.json` checked against the TypeScript parser.

## 2026-12-17 Three failing sealed/closure tests

- drift-session: test was stale (modelled the session as a memo function); `sealedDriftSessionV1` is a per-moment struct. Test now opens one session per moment and asserts a second comparison grows no map.
- shared-generation: production bug, `promoteBatchV1` with `limit=NaN` created zero workers and returned holes. Limit is now `Math.floor(limit)||1`.
- closure-law remote overlay worker: production regression, `dev/📸️cut` statically imported `rootDevHubRequestV1` from `dev/🌱️birth/🟦️.ts`, which dynamically reaches the whole playground and `@tailwindcss/vite`. The pure function moved to `dev/🌱️birth/🌐️hub-request/🟦️.ts`; all importers (cut, dev, hub dev-owner, tests) updated.
