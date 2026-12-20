# Dependency installer round 9

Blockers: g1-m10-520 (nx patch invalid), g1-m14-141 and g1-m07-291 (installer failed), g1-m07-287 (stale lock).

## Root causes

1. Patch (520, 141, and the tools-stage 291): the fleet store blob `c78fe448...` of `nx@23.2.0.patch` is the version written
   on 2026-12-18 04:24. Hunk at line 2047 reads `@@ -104,7 +110,7 @@` and the line `=== --version` lacks its quotes, so
   `git apply` reports `corrupt patch at line 2055` and Bun reports `failed to parse patchfile: [token]`. Two minutes
   later (04:26) the source was fixed (`@@ -102,6 +108,6 @@`, sha `3a6c5374...`, equal to `HEAD`). Workers kept installing
   the stale published copy. The source is intact on g1-server: `git apply --numstat` passes and
   `javascriptDependencyPatchFlawV1` returns nothing for both committed patches.
2. Lock (287): the lock dated before `axe-core` / `stylelint` were moved in the root manifest. `bun.lock` was regenerated
   (12:36) and `javascriptStaleLockTextsV1` returns no drift for the current tree. Workers still held the old lock.

Both are "source fine, replica or store copy stale". The fleet needs the current head to be replicated; no further
source change repairs the old blob.

## Detection at the source (new)

The stale-lock check already ran in `repo preflight` and the `lock-sync` land gate. The patch check only ran inside the
store producer (on every worker). Now, schema first:

- `patch-integrity/🧬️schema`: bilingual `Texts` (`invalid`, `missing`), `languages`.
- `patch-integrity/🟦️.ts`: `javascriptDependencyPatchTextsV1(root, languages)` (reads every `patchedDependencies` of every
  scope, names a missing or flawed patch with line and counts) and `javascriptDependencyPatchInputFilesV1(root)`.
- `repo preflight` refuses with those texts next to the stale-lock texts; the land `lock-sync` gate reports both; the
  land recheck keys the gate on lock, manifest and patch files, so touching a patch re-runs it.

Tests (`patch-integrity/🧪️tests/🟦️.ts`, 5 pass): truncated and missing patches are refused in en/de with the exact counts,
`git apply --numstat` (third party) agrees the patch is broken, the input list, and the wiring of preflight, gates and
recheck. The lock-sync suite (29 pass) is unchanged.

## Follow-up: which path handed the stale blob to the workers

Evidence from the fleet store (`/Users/Shared/semio-store/v1`):

- The worker checkouts are materialized from the replica manifest. In the newest snapshots (03:32 on 12-19) the entry of
  `nx@23.2.0.patch` is a `put` of sha `c78fe448...` with hlc `1797564274839-000000-g1-m14` (12-18 04:24, written by a
  worker). The fix (sha `3a6c5374...`) is written on g1-server at 04:26 but its blob first appears in the store at
  12-19 16:46:32, about 36 hours later and after the failures of 15:45. The last-writer-wins manifest therefore kept the
  bad put as the fleet head until g1-server published its edit.
- So the path is a stale replica copy (publication lag of the fix), not a cached install input. The Bun message
  `failed to parse patchfile: [token]` and the sha in the failure line are the bytes of the worker's own checkout file.
- The generation identity already includes the patch: `capture()` stores every read file (the patch too) in `material`,
  and `javascriptDependencyContentKeyV1` hashes path, length and bytes of each material file. A fixed patch always yields
  a new generation. This is now pinned by a test (content-key test: key differs for the two patch versions; capture
  feeds `material`; the integrity check runs before the key is computed).
- A generation cannot be captured from a patch that fails the integrity check: `projectPatches` refuses it with the
  typed `bootstrap.dependency-patch-invalid` before the generation key exists, so nothing is installed or stored. Old
  failed installs left no completed generation (`completedBindingsChanged: 0`), so there is nothing to retire.
- New: a patch that is well formed but that Bun refuses (does not apply to the pinned version, or any parse failure the
  hunk check does not model) was an opaque "Fixed Store dependency installer failed" (141, 291). The producer now maps
  Bun's `failed to parse patchfile` / `failed to apply patchfile` to the typed refusal
  `bootstrap.dependency-patch-rejected` (en/de) naming the staged patch, the digest of its bytes and Bun's words
  (`javascriptDependencyPatchInstallFaultV1`, schema `installerRefusalPatterns` and `stagedPatch`).

## Blocker state

Fleet status after the fix reached the store: no origin reports a current dependencies failure of these kinds
(g1-m12 last failed at 16:49, g1-m10 and the others moved on to later stages; g1-m03 and g1-m06 fail for unrelated
capacity reasons). The four resolutions hold; none was reopened.

## Tests added

- `patch-integrity/tests`: installer refusal typed by staged path and digest, bilingual text present, flawed patch refused
  before any generation key (7 pass).
- `storage/tests/content-key`: patch bytes change the content key (4 pass).
- `caching/texts/tests` has one failure not caused by this work: `reset.current-intent-changed` is unused by code.

## Not done

- Not reproducible locally beyond the above: no install ran (coordinator installs). The workers recover once their
  copy of the nx patch and `bun.lock` equals the head.
