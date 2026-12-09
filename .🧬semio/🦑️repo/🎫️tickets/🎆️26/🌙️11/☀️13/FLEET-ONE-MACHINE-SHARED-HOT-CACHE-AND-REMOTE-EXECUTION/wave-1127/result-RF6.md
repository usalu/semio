ready to land: /Users/ueli/semio-wave-sp/1207/SF1/b, /Users/ueli/semio-wave-sp/1207/DQ1/L2e, /Users/ueli/semio-wave-sp/1206/EH1/a (queue head SF1b L2e EH1a, precheck OK)

# RF6: three refused stages fixed and requeued (12/08 00:11)

## SF1b (B230935 typecheck refusal)
- Cause: the stage added `publicationAccessV1` to the first import line of the install test. The land baseline keys live reds by the exact source line of each diagnostic, so the known live TS7016 (untyped `../🟨️.mjs`) of that import no longer matched and counted as "caused by this stage" (only error: `🧪️tests/🟦️.ts(9,93) TS7016`).
- Fix: root cause instead of a line trick. New declaration file `🚀️launcher/📥️install/🟨️.d.mts` (precedent: `🗃️archive/🟨️.d.mts`) types the six exports of the installer. The import now resolves; the other importers (`🧷️no-touch`, `📥️install-contract`) typecheck clean against it.
- Proof (`repo stage typecheck`, `repo stage test`, foreground): the remaining 4 errors are the ledger's live reds (lines 12, 13, 119, 120: runtime/workspace .mjs declarations, `report.header`, win32 comparison), none new; no-touch + install-contract typecheck passed; install test file 7 pass, 0 fail.

## L2e (stale: `👁️observation/🟨️.mjs`, `🔎️owner-discovery/🟨️.mjs`)
- Cause: peers edited both files after the stage base.
- Fix: 3-way `git merge-file` (stage / base blob / live) for both, no conflicts; bases refreshed to the live sha256 and new base blobs stored.
- Proof: typecheck: 42 errors, all in files outside the stage: 41 are the ledger live reds (owner-checkpoint tests 35, resident host 4, ledger 2) and 1 in `⚡️caching/🕸️graph/🔏️seal/🎯️selection/📤️publisher/🟦️.ts(69)` caused by a peer's mid-edit of `📤️publication/🟦️.ts` (mtime 23:42), unrelated to this stage. Tests (declared set, 6 files): observation 70 pass, exhaustive-hold 3, round-release 4, inference 5, script-inputs 4, admission-memo 17, 0 fail.

## EH1a (stale: edit-health `🧬️schema/🔣️.json`, B223438)
- Cause: live added the `Staleness` definition (and `stalenesses` in `Fixture`) next to the stage's `Settlement`/`SettleFixture` addition; the same hunk conflicted.
- Fix: merged by hand keeping both sets of definitions in order (Settlement, SettleFixture, Staleness, Fixture); JSON validated; `🟦️.ts` merged cleanly; all bases refreshed.
- Proof: typecheck passed (8 files, 5 importers, 28 errors elsewhere not counted); tests: edit-health 44 pass, settle 6 pass, 0 fail.

## Queue
SF1b, L2e, EH1a were not queued (removed after the refusals); appended with their old ids and no deps (PF1b, H445A1f, N9c, H476d already depend on EH1a/L2e), precheck OK, moved to the head with head.py.
Rebase helper: scratchpad `rebase.py` (not kept in the repo).
