# Replica publish delay round 9 (`nx@23.2.0.patch`, 36 hours)

Question: why did the fixed `nx@23.2.0.patch` (sha `3a6c5374...`, written 12-18 04:26) reach the fleet store only on
12-19 16:46, while every worker kept the malformed `c78fe448...` of 04:24?

## Verdict

The premise "a local write on g1-server was held back by a guard" is not what the store shows. The coordinator never
had an unpublished edit; the fleet was split by how the receivers read a chain of puts of a held origin. The
publisher guards (stale-overwrite, echo, hold, authority republish, lost-layout, daemon downtime) were each checked
and none of them touched this path.

## Evidence (all read-only)

Journal of origin `g1-m14`, segment `000000000129.jsonl`, lines 3450 to 3456 (four puts of the one path, each on the
base of its predecessor, the last two as members of change sets with the loader test):

| hlc (ms, UTC) | sha | base |
| --- | --- | --- |
| 1797564274839 (03:24:34) | `c78fe448` (malformed) | `12b43fcb` (head of g1-m16) |
| 1797564280710 | `aa33297c` | `c78fe448` |
| 1797564341184 | `7c14dc0f` | `aa33297c` |
| 1797564371316 (03:26:11) | `3a6c5374` (fixed, equals HEAD) | `7c14dc0f` |

So the fixed content was published by `g1-m14` itself two minutes after the bad one, not by g1-server.

- g1-server journal (segments 1481 and 1482) has no event for the path between 03:24 and 15:46 (the nearby puts are
  other files). `held-stale.jsonl` of g1-server has no row for the path, `lost/stale-writes.jsonl` does not exist,
  `lost/` has no copy of it, and `conflicts/events.jsonl` does not name it: no stale-overwrite finding, no hold, no echo.
- g1-server daemon log (`~/Library/Logs/semio-fleet-replica.log.1`): `Applied 1 change(s)` at 03:24:39, 03:24:42,
  03:25:42 (two: the change set), 03:26:10 and 03:26:15: it applied all four links one by one as they arrived. Its
  checkpoint holds head `3a6c5374` with the ring `e37e5cab, 12b43fcb, c78fe448, aa33297c, 7c14dc0f` (the four links in
  order). The daemon restarted at 04:40Z, 11:51Z, 12:38Z and later, none of which matters: the file equalled the head
  and nothing was left to publish.
- Newest snapshot of g1-m04 (`1797684374590`, 12-19 13:47): the manifest row of the path is the first link,
  `{hlc: 1797564274839-000000-g1-m14, sha256: c78fe448...}`, although the snapshot cursor of g1-m14 stands at segment
  130, behind all four events. The same snapshot misses the later links of other held-origin chains (a scan of the
  retained segments finds 4337 paths whose newest event is not the manifest winner, 100 of them from g1-m14).
- The 16:46 event is `1797695194091 g1-server put 3a6c5374 base c78fe448` (15:46:34 UTC) preceded by the row of
  `.cache/f/quarantine.jsonl` `{outcome: reasserted, stale: c78fe448, restored: 3a6c5374}` at 15:46:31: an operator
  `reassertHeadPathsV1` republish of the journal head over the pinned stale content. It is a deliberate revert on the
  stale base (every receiver admits a put on its head), not a late publish of an edit.

## Root cause

The publish floor (`hold_stale_publisher`) holds the events of an origin whose attestation is below the floor and
releases the genuine puts (`partition_held`, twin `partitionHeldV1`): a put on the head, or on an own line of the
origin that contains the head, whose content is not older. The release was judged against the head the batch started
from. In a batch with several links of one chain only the first link names that head as its base:

- link 1 (`c78`, base `12b4` = head): released;
- link 2 (`aa33`, base `c78`): head still `12b4`, base is not the head, the own-line check needs the head in the line
  (it never is: the head belongs to another origin): held; links 3 and 4 likewise.

A held event is never applied and never revisited (the cursor passes it), so every receiver that read the chain in one
read kept the first, malformed link for good. A receiver that read the links one by one (g1-server, caught up, polling)
released each in turn. Workers with a backlog (apply p50 5 s, hundreds of events per read) read the chain together; the
snapshot writer did the same, so joiners and snapshot jumps inherited the first link. Nothing was left on the
coordinator to publish (its head and file were already the fixed content: an unchanged file emits nothing), and the
healers could not see it: the held rows exist on the receivers only, and the healer judges the coordinator's own held
ledger.

The 36 hours are the time until an operator noticed the failing installs and ran the reassert.

## Fix

1. `partition_held` (Rust, `⚙️engine/🦀️.rs`) and `partitionHeldV1` (TypeScript, `🔁️replica/🟦️.ts`) judge each event
   against the head as advanced by the events of the same batch that were released (`running` map; the ring learns
   the step so the older-content test sees it). Links that stay held do not advance it. A batch now ends on the same
   head as the links read one by one.
   Tests: Rust `a_chain_of_puts_of_a_held_origin_read_in_one_batch_is_released_link_by_link_and_equals_the_links_read_one_by_one`
   (before the fix: head `2222...` instead of `4444...`), TypeScript `publish-gate.ts` "a chain of puts of a held
   origin read in one batch is released link by link ..." (fails with the old head lookup, passes now).
2. Self-check that makes the class visible (schema first, `🎣️tiers/🧬️schema/🔣️.json`):
   - `UnpublishedEditPolicy` (bound 300 s, repeat 1 h, 4096 watched paths, log `.cache/f/unpublished-edits.jsonl`) and
     `UnpublishedEditCase` with 9 shared vectors; verdict `none | watch | report` in Rust
     (`unpublished_edit_verdict`), TypeScript (`unpublishedEditVerdictV1`) and the Python oracle (236 vectors, 0
     mismatches).
   - Engines: Rust `⚙️engine/👀️unpublished/🦀️.rs` (`Replica::watch_unpublished`, called by `publish_paths` after every
     pass) and TypeScript `watchUnpublishedV1` (called by `publishOnceV1`). For every path of a turn that stayed
     unpublished (retry list, apply queue, or a turn that scanned nothing because the publish was blocked) the file
     is compared with the manifest winner; a file that differs and is newer than the winner is watched, and after the
     bound it is logged once per digest and repeat interval with reason `held-back` or `waiting-apply`, its digest and
     stamp and the winner's digest, origin and hlc.
   - Reporter `🔁️replica/📣️unpublished-report/` (closed record schema, bilingual summary, detail and fix suggestion,
     fleet scope, severity degrading, one blocker per path), started by the boot supervisor next to the stale-write
     reporter (`🛟️supervisor/🟦️.ts`).

## Tests run

- Rust: `semio-framework-replica-engine --test scenarios` 190 pass (new: chain, unpublished edit watch), `--lib` 1
  pass; `semio-framework-replica-tiers` 30 pass; `semio-framework-replica-daemon` 58 pass.
- Bun (pinned): `🎣️tiers/🧪️tests/🟦️.ts` 497 pass, `🚪️publish-gate.ts` 5 pass, `👀️unpublished.ts` 2 pass,
  `📣️unpublished-report/🧪️tests/🟦️.test.ts` 4 pass (Ajv validation of the engine's lines, real Blockers),
  `🧓️stale-ring.ts` 13, `🔏️held-rebuild.ts` 2, `🧳️change-sets-fleet.ts` 9, `🧓️stale-base.ts` 5, `🩹️heal.ts` 9.
- Python oracle of tiers: 236 vectors, 0 mismatches (before adding the three-language vectors, 227).
- Failing and not caused by this work: `🧬️held-ancestor.ts` replay test (same failure with the fix switched off; it
  compares against git HEAD blobs), `🛟️boot.ts` two loop-blocked tests (the macOS `sample` call returns no stack
  sample here).

## Not done

- Receivers that already held the chain keep it: their cursors are behind it. The fleet repair stays the operator
  reassert (`repo replica quarantine --reassert`, as done at 16:46); the new self-check does not see it because the
  coordinator's own file equals its head. A divergence check (coordinator head against what the attestations of the
  receivers report per path) would, and is the next step.
- The new binary reaches the workers with the next code generation; the Rust change is native only after that.
- The TypeScript verdict twin of `watch_unpublished` has no Python oracle of the engine scan (the verdict has).
