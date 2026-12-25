# 🗳️ Proposal: a shared document keeps every edit, a refused one without effect (2026-12-24)

Not part of `feature-conflicts-on-l1.patch`: this is a contract of all plugins. Code: `proposal-keep-refused-edits-on-l1.patch`
(one argument; applies to l1 alone or together with the feature patch; **uncompiled**, tests not adapted).

## Today
`ingest_remote` replays `order[k..]` under the replica's `MergePolicy` (`🏪️store/⚙️engine/🧳️bundle/🦀️.rs:805`). An edit whose
own message the policy rejects (`Normal`: Error and Fatal) is quarantined: a remote one never enters this replica's history,
an own one stays in the history and is excluded from the fold. It lives in a local `Conflict{Quarantined}`. Accept and
Discard are local; the policy is a per-replica setting. Frozen in ticket
`26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS`, contract-freeze §C5/§C6.

The replicas can also **differ** today: history steps (undo, withdraw) replay without quarantine, so when such a step
removed an edit's target, the author keeps the edit while a receiver quarantines it. Found before in
`26/07/22/GET-LOWPOLY-WORKING-END-TO-END/multiuser-2026-12-23.md` (decision 2), where lowpoly worked around it by turning
every vanished target into a warned no-op. That workaround is per plugin; this proposal removes the cause (read, not
reproduced here).

## New rule
Remote ingest replays under `LaissezFaire` whatever the replica's policy: every causally ready edit enters the history; a
refused one applies nothing and carries its messages. `Fatal` (invariant, duplicate id, no inverse) still quarantines.
The replica's policy keeps governing **local** dispatch and composed group dispatch, unchanged.

Why it fits event sourcing: the log is the same on every replica, the outcome is a fold of the log, and a later history edit
(withdraw the blocking edit) makes the refused one apply again, for everybody, without any new event.

## Contracts that change
| Contract | Change |
|---|---|
| Contract-freeze §C6 (ingest verdict per edit) | remote verdict no longer depends on the policy |
| `ConflictKind::Quarantined`, `ConflictStatus::Discarded`, `ResolveConflict` | raised only for Fatal; Accept/Discard become rare |
| `ConflictKind::Degraded` | now also raised for kept Error outcomes (level ≥ Warning); its Discard stays refused |
| `MergeReport.accepted` | true for kept refused edits; `replayed[].messages` carries the refusal |
| `mergeNoticeV1` (`⚖️merge-notice`) | a refused remote edit now yields the degraded notice instead of the silent badge |
| Atomic group ingest (`required_edit`) | a refused member of an atomic edit no longer refuses the whole receive |
| Settings › Conflicts, both shells | quarantine rows mostly disappear |

## Tests that must be rewritten (they assert quarantine under Normal or Vigilant)
- `🏪️store/🧪️tests/🌈️bin-03/…/⚔️modify-vs-delete-quarantine-and-testkit-wiring-laws` (all of it: lines 12, 107, 129, 240, 264)
- `🌈️bin-03/…/🛡️conflict-robustness-and-composition-pin-laws` (53, 143)
- `🌌️bin-04/…/🧾️document-text-metadata-conflict-and-preview-wire-laws` (189–246)
- `🌌️bin-04/…/🌌️stateful-current-and-space-history-laws` (302), `🧪️supersede-law` (225, 387),
  `🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws` (181, 238, 299)
- `📡️spr/🧪️tests/⚖️protocol-laws/🏛️policy-merge-and-corpus-laws`, `🔌️plugin/🧪️testing/…/👯️paired-apps-history-and-convergence-laws`

The list is from reading names and grep hits; a test run has to confirm it.

## Size
Roughly unchanged: a quarantined edit's envelopes are already persisted inside the conflict. Kept refused edits add their
history row and message rows (inverse is empty), and they **count against the history capacity** (`history.full`), which
quarantined ones did not.

## Replicas with mixed versions
There is no compatibility layer in this repo, and none is proposed; all replicas of a document must update together.
What would happen otherwise: at the moment of the refusal both show the same picture. After somebody withdraws the blocking
edit, a new replica applies the refused edit and an old one does not (it is excluded there): **the pictures differ**. A
withdrawal of the refused edit itself names a mutation the old replica does not hold. Documents already holding an open
quarantine keep excluding those edits; no migration (greenfield).

## How the answers then work
The refused edit is an ordinary history entry with an error message, so `concurrencyChoices` offers all four (no code change
in the feature patch): **Keep mine** withdraws the blocking edit, the replay applies my edit; **Keep theirs** withdraws my
edit; **Keep both** puts the withdrawal into an alternative; **Show** reveals the row. All four are shared and restorable.
Until then the only answer for a held-back edit is **Dismiss**, which discards the local quarantine, and the notice says so.
