# Expiry of delete rows: the design against the code (22/23 Dec)

Source read: the scratch tree (`S/tree`, slice 2 in progress), paths below `🤝️shared-worktree/`. Line numbers are of that copy and drift; the function name is the anchor. Rules: `🔁️replica/🪦️expiry/` (Rust, TypeScript, schema, vectors, Python oracle, model).

## The five questions

| # | Premise | Verdict |
|---|---|---|
| 1 | hlc only grows within one origin | Holds through the clock only; not enforced at the append door |
| 2 | An attestation carries what a floor needs | Holds, with two corrections |
| 3 | Retired and returning origins are covered | **Fails** for a retired sender |
| 4 | Delete rows are never dropped today | **Fails**: snapshots drop them after 90 days |
| 5 | A snapshot jump handles rows the snapshot lacks | **Fails**: they stay |

### 1. hlc monotonicity
- `📒️journal/🕰️hlc/🦀️.rs` `tick` takes `max(wall, last.ms)`; `merge` refuses more than the future bound.
- Restart: the clock comes from the state (`💽️engine-persist` `load_state`, memo `clock`) and `Replica::open` merges the own head (`⚙️engine/🦀️.rs`, `read_head` … `hlc::merge(…)?`).
- `📒️journal/✍️append/🦀️.rs` `append_events_marked` does **not** refuse an event at or before the head's hlc (nor does `appendEventsV1`).
- TypeScript swallows a failed head merge (`🔁️replica/🟦️.ts`, `catch{}` near 1421). State up to 60 s old, head unread and a clock set back would write an older hlc.
- Rule added: `append_admits(head_hlc, event_hlc)` in the append door, both languages.

### 2. Attestation
- `🩺️attest/🩺️attester/🦀️.rs`: `cursors` (own position = how far it read itself, not the journal end), `hlc` (clock at the same loop turn), `wallMs` (time of writing; a heartbeat re-attests an old turn). `wallMs` must not serve as a floor.
- Floor of member M: the attested `hlc` only if the attested own cursor reached the journal end **and** everyone read to the end; else the hlc of the last event before `read(M)`.
- "Fresh" (10 min) is not needed for safety (old facts are only more careful); kept so that `status` names a silent member.
- Missing in the design: journals of **retired** origins. Their unread events must hold `through` too; they belong in `cursors`. A lifted record (`retired: false`) is a member.
- Missing: a member whose code cannot read `forget` must hold forgetting back (see the wiring, "Older builds"). Rule: reason `old-code`.

### 3. Retired and returning origins
- Today `refuse_retired_puts` (`⚙️engine/🦀️.rs`) with `retired_put_verdict` (`🎣️tiers/🦀️.rs`) admits a retired origin's put as "new-path" when the path has no row, and a retired machine publishes first puts of new paths (`publish_new_paths`). The delete row is what refuses a stale put today.
- The design holds such a put only "at or before `forgotten`". A retired sender's stale put carries a **new** hlc, so it passes.
- Worse, admission would depend on whether the receiver had folded the `forget` yet: two machines, two trees, for good.
- Adapted: a retired origin's event after its retirement is refused even on a rowless path. **A retired machine publishes no new paths any more (a feature is removed; decide).** Probation needs nothing: it already needs a head.
- Everyone: an event at or before `forgotten` on a rowless path is `late`, held and shown, judged inside `fold_admitted` (adopting too). A released hold is not judged again (`read_before`): its hold kept the rows.
- Open, older than this work: a retirement record holds only the latest state, so a joiner after a lift replays puts others refused (the audit log has the intervals; `fold_store` applies no retirement verdict at all).

### 4. Where delete rows are read or written
| Reader | Place | Effect of a forgotten row |
|---|---|---|
| New-path put verdict | `new_path_put_verdict`, `⚙️engine` `refuse_retired_puts` | the `late` net and the retired refusal replace it |
| Probation | `probation_put_verdict` | needs a head put; unchanged |
| Reassert kind | `🔄️engine-refresh/📮️publish` (`lineage.knows`) | no register row: a plain new put |
| Stale-base and held puts | `hold_stale_puts`, `lineage::stale_over_delete` | lineage is in memory only; a restart already forgets it |
| Edited after marker | `edited_after_marker` | `knows_path` of the lineage remains |
| Publishing deletes | publish pass | a row that is gone publishes nothing |
| Proof digest, heads summary | `⚙️engine/🧾️proof` | live rows only: **unchanged by forgetting** |
| Compaction | `referenced_since` | counts delete bases in journals, not in snapshots: unaffected |
| Snapshot | `📸️snapshot` `write_snapshot` with `expired_tombstone` (`TOMBSTONE_LIFETIME_MS`, 90 days) | **drops delete rows today without regard to anyone's cursors**; replace with `forgotten` |
| State save and load | `⚙️engine/💽️persist`, `💽️engine-persist` | register and queue saved; the manifest is rebuilt from them |

### 5. A jump
- Rust `seed_step` folds snapshot rows newest-wins and keeps every register and manifest row the snapshot lacks: a machine that was away keeps a file whose delete is forgotten.
- TypeScript `adoptSnapshot` turns manifest live entries older than 90 days into delete rows and leaves the register.
- Adapted: `jump_verdict` on every register row at or before the snapshot's `forgotten` that the snapshot lacks: delete row → `drop`; file equal to the row → `lost`; changed → `publish`; queued or held entries of those paths go with them.

## The rule as built
1. `forget {through, cursors}`; `through` = the smallest floor over members and retired journals; issued at most hourly, only for at least 1000 rows.
2. Held back by: a member that never attested, is silent, runs old code, or has not been read by everyone.
3. Folded only when the own cursors reached `cursors`; pending forgets are saved with the cursors in one write.
4. Folding drops delete rows at or before `through` that nothing here reads (file present, queued, open or stalled set, held round, pending or conflicted entry), raises `forgotten`, and merges it into the clock.
5. Rowless events at or before `forgotten` are held. Retired senders add no path.
6. A jump applies `jump_verdict`. A joining machine holds a local-only file not newer than `forgotten`.

Property kept: no put older than a forgotten delete arrives unnoticed; no machine that was away brings a deleted file back; nothing local goes without a copy.

## Found by the model, not in the design
Each is a rule or a wiring step now: a held put must keep its path's delete row; a jump must drop holds on paths the snapshot lacks; a released hold must not be judged by the mark; a jump must publish (not remove) a changed file.

## Known gap, independent of forgetting
State rolled back by a crash (register behind the disk) can publish an applied and since deleted file again. The model showed it with and without forgetting in one run of an earlier schedule set.
