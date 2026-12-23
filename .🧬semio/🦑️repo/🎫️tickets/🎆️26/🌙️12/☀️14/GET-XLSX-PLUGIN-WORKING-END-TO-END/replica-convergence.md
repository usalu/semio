# Replica convergence, 2026-12-22

**Answer: no.** Today, replicas that receive the same events in different orders can hold different documents, and two merge
policies can too. The fix is staged in `Z/atomic-gesture`. Nothing is compiled; no Rust law has run.

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. Line numbers are the live tree (present rule).

## Cause

| Step | Source |
|---|---|
| Merge ingest replays the suffix under the local policy and judges each edit once | `S/⚙️engine/🧳️bundle/🦀️.rs:796`, `S/🔁️replay/⏩️replay-owned-state-operations/🦀️.rs:171` |
| A rejected edit leaves `applied_edit_ids`; a remote one is not even stored, only its envelopes in a `Quarantined` record | `S/⚙️engine/🧳️bundle/🦀️.rs:855` and the commit block below it |
| The fold excludes it for ever, so no later history change judges it again (also after reload) | `S/📒️ledger/🦀️.rs:672-681` |
| Undo and load use `Report` replay, which keeps a refused edit as a no-op and judges it again each time | `S/⚙️engine/🎞️live/…/🎞️event-sourced-history-reprojection/🦀️.rs:254` |
| Merge mode aborts the whole ingest on an apply refusal, `Report` records it | `S/🔁️replay/⏩️…:464-476` |
| 256 open records make ingest refuse the event | `S/⚙️engine/🧳️bundle/🦀️.rs:826` |

## Does it happen in the product?

| Setup | Diverges | Why |
|---|---|---|
| Hub, default `Normal` | yes | The hub holds no artifact state. It judges only unseen writes to the same part (`Warning`) and history transitions (`🛢️db/…/🚦️engine-submit-pipeline/🦀️.rs:201-205`), so it accepts. Its order is not the fold order: clients order by their own clocks, and an author applies its own edit before the hub sees it. |
| Hub, `Vigilant` | yes | It refuses some concurrent writes and the author retracts them (consistent), but disjoint-target semantic refusals still differ between clients. |
| Folder backbone | yes | Appended operations go through the same ingest (`S/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:302`). |
| Peers | yes | Same ingest. |

## Model (`S/🧪️tests/🧪️replica-convergence/🐍️.py`)

Independent Python, incremental replicas, every delivery order the dependencies allow.

| Present rule, smallest pair | Events | Results |
|---|---|---|
| Delivery order, `Normal`, no undo | `triple` (t15, creates `k`, gesture of 3) and `uses` (t45, sets `k`) | `k = 9` or `k = 1` |
| `Normal` against `Vigilant` | `claim` (t10), `warn` (t25) | `m = 3` or `m = 1` |

Both suspected cases are real. Case 2 (chain without undo) needs no chain: any edit whose precondition arrives after it is enough.

Wanted rule: 20 571 deliveries of 202 sets of 3 to 5 events (dependencies, undo, redo, gestures of 2 and 3), under three
policies, give one document, one refused set and, per policy, one set of records. The 171 corpus deliveries agree.

## Rule now in the stage

- Every released edit joins the log. The document is `fold(edits, transitions)`; merge ingest inserts and reprojects, the same
  path as undo and load. No conflict is an input of the fold (`fold_event_log` lost its `conflicts` parameter).
- One record per edit, derived from the replayed messages: `Quarantined` = no effect and the policy rejects it, `Degraded` =
  any other warning or worse. It closes when the verdict goes. Same identity on every replica.
- `report.accepted` = no edit of the batch is quarantined. The policy otherwise only refuses a local first apply.
- **Accept / Discard only set the record's status on this replica.** They no longer change the document or the causal graph, so
  nothing needs replicating. Forcing a refused operation in was never possible; a policy no longer withholds warned ones.
  Removing an edit for everyone stays its author's undo (the fold refuses a foreign `Revert`). `Degraded` + `Discard` stays refused.
- The open-record cap now limits records only. The atomic (original media) ingest no longer refuses a refused edit; it records it.

## Changed laws

| Law | Change | Why |
|---|---|---|
| `modify_vs_delete_quarantines_…`, `quarantine_discard_preserves_state` | The refused edit is in `applied_edit_ids` | It stays in history |
| Testkit `assert_quarantine_discard_preserves_state` (+ unit laws) | Only "state unchanged"; "never relayed" removed | A known event is part of the log |
| `ingest_remote_refuses_…_at_capacity` | Ingests, records nothing past the cap | Refusing an event diverges |
| `quarantine_message_clearing_…` | Both edits keep messages; two records | No withholding, one record per edit |
| `quarantined_accept_is_atomic_…` | Removed | There is no accept replay any more |
| `a_remote_event_rejected_by_policy_stays_quarantined_out_of_history` | Replaced: in history, no effect, accept changes nothing | Same |
| Host laws `workflow_history` | No `conflicts` argument | Signature |

`conflict-robustness` retirement, pruning and ghost-id laws are unchanged. I found no corpus or conformance fixture asserting the old rule.

## Files (stage; framework gate not compiled)

`S/⚙️engine/🧳️bundle/{🦀️.rs,🧩️atomic-ingest.rs}`, `S/📒️ledger/🦀️.rs`, `S/⚙️engine/🎞️live/…/{🦀️.rs,🛰️history-lane-commands-and-outbound/🦀️.rs}`,
`S/⚙️engine/📥️lifted/…/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs` (one call), `…/📒️store-log-operations/🦀️.rs` (one call),
`🖥️host/🔌️plugin-host/🗃️backbone-document/🦀️.rs`, `📡️replication/⚔️conflict/🦀️.rs` (docstring), the laws above, and the new
`S/🧪️tests/{🧫️fixtures/🧫️replica-convergence/🔣️.json,🧪️replica-convergence/{🐍️.py,🦀️.rs}}`. `registration.md` lists the Rust module.

Checked: both Python models pass; the edited `.rs` files parse with `rustfmt`; no staged file had drifted from live.
Types, borrows and imports were read, not compiled. The new Rust laws and the changed ones have not run.

## Open

1. **Check before landing:** native document initialization (`S/🏗️initialization/🔁️replay/🧬️native/🦀️.rs:129`) errors with
   "unsettled result fields" if a producer returns a message or refusal. A refused remote edit is now applied history, so such a
   document can reach it. Whether the shipped producers emit in `Prefix` mode was not traced.
2. Records are re-derived on remote ingest only. A local undo, redo or deferred replay leaves them stale until the next one;
   the hook is `settle_conflicts` after `adopt_reprojection`. The document is not affected.
3. Now without product callers, to delete: `replay_suffix_partitioned`, `ReplayMode::Merge`, `edits_for_ids`,
   `original_edits_for_ids`, `conflict_messages_for_edits`, the `excluded` parameter of `fold_history_for`.
4. UI texts and the TypeScript docstring of `resolveConflict` were not checked against the new meaning of Accept / Discard.
5. Part B edited the bundle during this work. Only exact replacements were used, but the bundle's doc block above
   `ingest_remote_merge` was replaced as one span; diff it when merging.
