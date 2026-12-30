# 🔀️ Merge ui-os-ts, 27/28 December

## Counts
- 281 plan paths (mtime before 02:50) in STAGE; 114 had conflicts (one sourcing schema index was resolved by the sourcing agent). No marker left.
- 15 files added from S26; 6 post-02:50 files carry small additive ports (below).
- Land exactly the 270 paths in `🗑️generated/ui-os-ts/land.txt`. Everything else of this area in STAGE is identical to LIVE or must not land; 51 post-02:50 paths still hold diff3 markers, others there are unreviewed.
- LIVE edits made after the first merge (11 files) were merged in again (old side from `STAGE/history.json`). LIVE kept moving: re-check mtimes before landing.

## Checks
- `bun` transpile and JSON parse of 302 stage files: no failure.
- `tsc` 5.9.3, STAGE (plus clean framework stage files) over LIVE, compared with LIVE alone. Remaining new diagnostics: `natural-source` not in `BrowserActorActionPublication.kind` (action-dispatch 188); `completions-rename-and-menu` 90 (file identical to LIVE); `table-host` test typing (`selected`, `limited`); vite worker plugin type for the kept gzip-engine plugin; `bun:test` types in three tests; one LIVE `erasableSyntaxOnly`.
- No test run, no vite build: unverified behaviour.

## Coordinator decisions
1. `55` post-02:50 paths hold BASE26/S26 content that LIVE lacks, because the plan's kept version is a later, different one (list: `🗑️generated/ui-os-ts/late-content-missing-in-live.txt`). The brief's "theirs = BASE26" does not hold for them. This is the largest open loss.
2. TextEditor: LIVE's `🟦️.tsx` (27th 10:08) and BASE26's are two parallel redesigns. All 13 TextEditor paths of mine (and the text-input oracle) are LIVE again; BASE26's editor work (rename hook, assists, text draft, completion trigger) needs one hand merge of the whole folder.
3. Ports into post-02:50 files (additive, from S26; land them or the build loses imports): `narrowFirstWindowIdV1` (window-scope), core download channel/report (actor core-modules), `scheduleDemandFrame` (canvas renderer), `refreshGivesUpV1` (module-loader), `preparedChildOps`/`cancelled` (handle-contract), `text-owed` (input-ledger).
4. Removed from kept: the "later example pick supersedes" input path (needs shell-actions, program-dispatch, shell-core-state from BASE26).
5. Rust of the other areas must agree: `admission.json` now `archiveLimit` 134217728 with `recordLimit` 12201611.

## Judgement calls (same feature built twice: LIVE form kept)
- Progress pacer over throttle; dead-actor router plus kept terminal-actor path; `handoffEffects` over `admitEffects`; hold/withdraw notice (with kept slow-only timing); shell session ids; `UI_NUMBER_CLEARABLE_COMMIT`; surface name context; paged contributions; dag label painter (kept readable-caption filter dropped); gesture lane (kept `onCommitted` dropped, no caller); tooltip/aria fixes of both.
- Combined: superseded faults are silent on top of LIVE's quiet/park router; command shortcuts keep field ownership and take LIVE's overrides; clipboard ownership covers copy, cut and paste; presence roster stays `role=status`; trinity schema index keeps LIVE's `query-result`; test lists are unions.
