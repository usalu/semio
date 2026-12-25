# Handover: worker recovery (24 December, ~08:25)

Stopped on the user's halt. No agent, retry, saver or test of this session is running.

## Saves (`~/.local/share/semio/`)
First pass and same-size pass finished for all five; every checked copy matched its hash, none bad.

| machine | complete | open |
|---|---|---|
| g1-m03, m04, m05, m06, m13 | `unpublished-edits-2026-12-23-full/<o>/` + `<o>.jsonl` | files over 1 MiB, a few gone; copy commands: `unread-hub-absent-2026-12-23.md` |
| m07 | `m07-unsent-2026-12-23/` (by the native session) | none known to me |
| m14 | `unpublished-edits-g1-m14-manifests-2026-12-24/{tree,files.json}` (29 manifests) | other content differences not compared |

- Names garbled by the mesh were re-read for the first pass; whether any same-size rows are still unread for that reason is not checked.
- Nothing is to be cleaned, resynced or switched on for m03, m04, m05, m06, m13 without a new order.

## Roots list (consistent, rebuilt after the m14 save)
`save-roots-2026-12-23/roots.jsonl`: 14 saves, 216,410 relied rows (155,650 saved, 60,760 in store only), 103,706 saved files, 1,295 MB, 46,030 store contents still needed. Rebuild: `python3 -I save-roots.py`. "Fleet: reclaim disk and unload the hub" has **not** been told it is final.

## g1-m14
- Probe fix is live: m14 withholds nothing.
- Missing against the hub: 3 files. Two were deleted by g1-m03 (leave them). `ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui/con.mjs` (never journalled) is still missing: neither a touch nor an edit and revert on the hub brought it, and no journal row appeared.
- The transient-preparation-law manifest is there. 29 `Cargo.toml` differ from the hub, 28 with content found neither in the journal nor in recent git history (possibly m14's own edits: do not overwrite). A hub stage with all 29 passes `cargo metadata --no-deps`.
- The probe's error line drops cargo's `Caused by:` chain: append the last line when one exists.

## Machines not serving fully
| machine | cause | cure | person |
|---|---|---|---|
| m08 | land agent crash-loops (`/gates/sideBySide is required`), native "operation catalogue differs", readiness record stale | new binary / current code, then service restart | no |
| m10 | sync deliberately off since ~00:35; `build:neutral-child` exit 124; "git config-unreadable" | ask who switched sync off before switching it on | yes (decision) |
| m12 | replica daemon dead: boot loops on "exact declared managed workspace generation path required" | boot program fix or re-provision | no, needs a restart order |
| m15 | serving; only fleet-host/worker-status held; host name clashes with m18 | macOS grant; `repo fleet hostname apply` | yes for the grant |
| m22 | native held (macOS grant), EACCES on `/Volumes/semio-store`, unsealed binary (receive only) | grant, then retry | yes |

All 21 workers wrote nothing to the store from ~07:41 to ~08:00 and recovered; cause not found (NFS connections stayed established).

## Cargo proofs: none
No check on m14, m16, m18, m20 reached cargo. Refusals in order: headroom/memory admission (6144 MB), stale replica cut, scheduler unavailable / no registration, "no ready checkout candidate" (working, cargo, memory-low). Script: `repo fleet run --on <m> cargo check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🏭️generator/🔁️codec/📦️packages/🦀️rust" --language=en`.

## Dropped edits (`dropped-versions-2026-12-23.md`)
189,051 rows: 16 contained, **181 merge cleanly, 3,065 real conflicts or unjudgeable** (1,450 no base, 1,412 content gone from the store), 185,789 deliberate skips. Last 24 h: 70 clean, 132 conflicts. List: `unpublished-edits-dropped-2026-12-23/dropped-b-c.json`; 2,907 contents are roots. 22 Cargo.toml merged live (not compiled); nothing else merged.

## history-paths
`history-paths-port-stage`: compiles, 16 engine tests fail, **do not land**. Baseline not run (`history-paths-baseline-stage` holds the unchanged 8 files). `🔁️replica/🟦️.ts` has moved since the port's base, and "publish changes as complete logical groups" changes the same crate: re-check both first. "Remote access that repairs itself" has no baseline.

## Stages (`~/.local/share/semio/`)
`history-paths-port-stage`, `history-paths-baseline-stage`, `m14-manifest-stage` (diagnosis only, never land). Landed: `probe-nodeps-stage` (rollback `probe-nodeps-stage-20261224T032518-0a06c1`). `pack-check-resume-stage`: 10/10 pass, may queue.

## Next step
1. Run the baseline: `repo stage cargo ~/.local/share/semio/history-paths-baseline-stage --language=en -- test -p semio-framework-replica-engine`.
2. Run the four cargo checks on a quiet fleet.
3. Tell the disk session the roots list is final.
4. Decide on the 181 clean and 3,065 conflicting dropped edits.
