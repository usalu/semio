# 📝️ sonnet-replica-lineage (2026-12-12)

## Verdict
1. The blind re-put wave of g1-server is over and the guard is already in the engine; I changed no code. Oracle (script `🧰️sonnet-replica-lineage/oracle.py`, journal `/Volumes/semio-store/v1/origins/*/segments`): g1-server puts with `base:null` whose sha differs from the folded head and was an earlier version of the path = 0 since 11.12 16:00 (4094 blind puts scanned) and 0 since the new bootstrap snapshot (12.12 03:27; 118 blind puts). On 11.12 there were ~10,700 regressing puts (02:xx 928, 03:xx 9273, then 202/34/95/175, last at 13:xx).
2. Another agent (lane SW) shipped the fix as the recent-hash ring: `⚙️engine/🦀️.rs` `hold_stale_puts` / `ring_holds` / `learn_heads` / publish-side `manifest_queued` check, `🎣️tiers` `ring_holds(.., saw_head, reassert)`, TS `ringVerdictV1`, `sawHeadV1`, `reassertHead`, `lineage::stale` kept. Also the retirement gate (`retired_put_verdict`, `probation_put_verdict`) and the publish floor (level 2).
3. Not added by me: a second guard plus lineage fixture case. The engine file on this disk is stale (see below), does not compile (E0061 `ring_holds` 4 vs 6 args, E0609 `refresh_previous`, `checkpoint_good`), and the SW team is mid-port; a new edit would be overwritten or clash.
4. This Mac (g1-m03) is why its tree is stale: g1-server retired origin g1-m03 on 12.12 03:30 (record `origins/g1-m03/retired.json`, hlc 1797041436558, reason stale-base-write). While retired the daemon publishes and applies nothing, 146,650 files queued. `origins/g1-m03/attest.json` already attests `publishCode: 2` (wallMs 1797047358886, daemonDigest c0d5b3c0...), so the precondition named in the retirement reason is met.
5. I did NOT lift the retirement: it is a gate set by g1-server, only its owner or the user may lift it. Exact step below.

## Stale engine file (lineage proof, not reverted)
`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs`: local `32cdf5c7` (g1-m03 put 11.12 10:51). Journal chain by base pointers: 32cdf5c7, f4535912 (server 13:16), 90fb0b17 (m05), e0875a75, f762746c, f1f938c1, 5c03ad80, 25fb1b03, 2e3d6bb5, head `197c9788` (g1-server 12.12 03:29, 78052 bytes vs 65347 local). It is behind, not a stale put. It heals when the queue is applied after the retirement lifts.

## Staffage and house ticket paths that differ from the journal head (script `staffage_drift.py`, 5 days, 3480 paths, 84 differ)
- 53 files BEHIND: head descends from the local sha by base pointers (apply will update them; nothing local lost). All under `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/*` (`🥒️.feature` from g1-m05 11.12 20:15 to 20:18, `🐍️.py`/`🟦️.ts` from g1-server 11.12 19:47).
- 26 files with a local sha that is in no journal put (newer unpublished local work, plus the stale server heads at 11.12 04:xx to 12:40): staffage `🔨️modules/🎨️depiction/{🟦️.ts,✂️section,🏛️drawing,🔭️views,🏛️drawing/📏️agreement}`, `🔨️modules/🗂️catalog/🏠️house/🟦️.ts`, `🗂️catalog/🌳️vegetation/{rowan,tulip-tree}/🔣️.json`, `🧬️schema/{🔣️.json,🟦️.ts}`, and the house ticket `assets/<slug>/{🔣️.json,author-*.py,model.py}` for the 5 houses, `replica-publish-stall/{held-paths.txt,own-skips.txt,rollout.sh}`. These are the local versions that must survive. I did not touch them. Safe copy (short hashed names, with manifest) in `🗑️generated/sonnet-replica-lineage/local-newer-backup/` (24 files; two paths have no local file).
- 5 files where the local sha is in the journal but the head does not descend from it (concurrent branches): see `drift.json` entries `localInJournal:true, headDescendsFromLocal:false`.
- No proof of a stale blind re-put on any staffage or house path since 11.12 13:00.

## Rollout (needs a person or the retirement owner; I did not run it)
1. Confirm `repo replica status` shows publish level 2 attested (done above).
2. Lift: `bun .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/sw-retire.ts g1-m03 undo` (the status text names `retire g1-m03 --undo`, but this binary has no `replica retire` subcommand). A probation applies to puts after the lift.
3. Let the daemon drain 146,650 queued files; then check `.cache/f/lost` for paths containing `staffage` or `SINGLE-FAMILY` (`ls .cache/f/lost`) and compare with the 26 backups.
4. `fleet-mesh` sidecar is restarting (`start-stalled no beat 602 s`, 8 restarts); not investigated (SW or mesh lane).

## Files
Created: `🧰️sonnet-replica-lineage/{oracle.py,history.py,staffage_drift.py}`, this report, `🗑️generated/sonnet-replica-lineage/*` (delete after the lift). No source file changed.
