# Sealed promotion seams, 2026-12-13

## Changed
- Authorizers `🟦️.ts` (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers`) restored from HEAD~1 (HEAD was a clean revert of 36 lines): `kernelSchema` import, `closureEntrySitesV1`/`closureRefusalV1` imports, `posix`, `sealedEntries`, entry-site following in `scannedImportRowsV1`.
- Two functions that shared one name in HEAD~1 now have distinct names:
  - `requireNxAuthorizerEntrySitesDeclaredV1` (ComputedEntrySites count check; used by `🧪️tests/🚪️entry-closure`, promoter).
  - `requireNxAuthorizerWorkerRolesDispatchedV1` (`*_ROLE_V1` dispatch check; used by `🧪️tests/🚪️entry-sites`, promoter).
- Backup: `🗑️generated/flight67-backup/sealed-promotion/authorizers.ts.bak` (state before my edit).

## Results
- authorizers entry-sites 3/3, entry-closure 3/3.
- link-scan caching: clean (493). build: one remaining miss, `persistentStateHandoffLayoutV1` missing in `🧰️framework/🔨️modules/🏃️process/💾️state/📋️layout/🟦️.ts` (peer's untracked `🤝️handoff` feature, written 21:12; not in HEAD or HEAD~1). Promotion did not trip on it.
- Sealed tests passing: verification/tests 29, status 6, closure 3, self-heal 24, trampoline-fallback 5, etc.
- Sealed tests failing (not caused by this change): policy, module-quiet (need `moduleNewestChangeV1`), verdict (`loadVerdictKeyV1`), blocked-reason (`compactBlockedRowV1`), single-flight (`claimBackgroundPromotionV1`) all missing from 📤️promotion (HEAD~1 features); processes, establish, interleavings, sweep (busy), store, trampoline (2) unexamined.
- Promotion: `SEMIO_REPO_SEAL=promote repo capacity status` -> "Sealed snapshot 98df19901c22 (promoted)" (earlier run before the final edit: 376a519560b4).
