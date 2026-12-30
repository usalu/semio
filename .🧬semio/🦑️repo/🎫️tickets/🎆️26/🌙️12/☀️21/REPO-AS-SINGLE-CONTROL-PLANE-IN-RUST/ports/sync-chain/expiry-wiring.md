# Expiry of delete rows: wiring, door by door (nothing wired yet)

Paths below `🤝️shared-worktree/`, in `S/tree` while slice 2 is being written; anchor on the function names. Crate: `🔁️replica/🪦️expiry/` needs a `📦️packages/🦀️rust/Cargo.toml` (std only) as a workspace member. Do not use `semio_framework_replica_boundary::normalize`.

## 1. Journal event
- `📒️journal/🧬️schema/🔣️.json`: add `ForgetEvent` to the `Event` oneOf (definition in `🪦️expiry/🧬️schema`: `version, hlc, operation:"forget", through, cursors`).
- `📒️journal/🧾️event/🦀️.rs`: `Operation::Forget { through, cursors }`; `Event.path` is meaningless for it (empty, never written). `event_shape`, `from_value`, `to_line` get the fourth closed shape (no `path`, no `base`). `📒️journal/🟦️.ts` `isEventV1`, `requireEventV1` the same.
- `📒️journal/🧮️fold/🦀️.rs` `fold_events`, `foldEventsV1`: a `forget` makes no row and never wins.
- Every consumer of `event.path` must skip it first: `fold_admitted`, `admit`, `refuse_retired_puts`, `hold_stale_puts`, lineage, compaction `referenced_since`, history.
- `✍️append` `append_events_marked` / `appendEventsV1`: refuse with `append_admits` when an event is not after `head.hlc`.

## 2. Older builds reading a `forget`
- Rust `📖️read` `read_event_spans`: `Event::from_value` refuses; the line is an object with a numeric `version`, so `Corrupt{newer: true}`: `read_failed` reports `newer-code`, never quarantines, and that **whole origin stalls** until the build is updated.
- TypeScript `readEventSpansV1`: throws "unsupported event version … waits for newer code". Same stall.
- Old `read_one` of snapshots wants exactly 3 members: a snapshot with `forgotten` is refused.
- Therefore: no `forget` and no `forgotten` member before every member attests that it reads them, and write `forgotten` only when it is not empty. The attestation schema is closed: add `journal: 2` to `Attestation` (attester, `plain()`, schema, TS twin). **Open: check how an old reader treats the unknown attestation member before adding it**; if it rejects the record, derive the level from the attested `code` against a floor, as the publish gate does.
- Retired or long-off old-code machines do not hold forgetting; on return they stall on that origin and take the newer-code upgrade path.

## 3. Engine state
`⚙️engine/🦀️.rs` `struct Replica`: `pub forget: semio_framework_replica_expiry::State` (`forgotten: String`, `pending: Vec<Forget>`).
- Save: `⚙️engine/💽️persist` `snapshot()`, a memo `forget` beside the kept and sets memos. `💽️engine-persist` `Snapshot::write` writes memos and `cursors` in one checkpoint, which gives the needed atomicity.
- Load: `Replica::open`, after `replica.sets.restore(…)`: decode the memo, then `replica.clock = hlc::merge(clock, forgotten)`.
- `drop_for_refold` (`⚙️engine/🧾️proof`): reset both.
- TypeScript: memo `forget` in `keepState` / the state load (`memoJson(memo,"cursors")` neighbourhood).

## 4. Follow (folding)
- `fold_round` and `foldStoreV1`: a `forget` event is queued into `pending` (not folded as a path), then after `cursors.insert` of the round call `fold_forgets(state, own cursors, origins)`; when it returns a higher mark, run the row pass.
- Row pass: `row_goes(Row{…})` over delete rows of `manifest` and `files`, in slices (bounded per turn, cancellable; progress through the existing progress notices). Facts: disk (lstat), `queue`, `sets`, `stuck`, `echo_held`, `kept_edits`, `held_edits`, `pending`, held rounds, conflicts.
- The remembered verdicts and `bases` of dropped paths go too.

## 5. Publish verdicts
- `fold_admitted` (`⚙️engine/🦀️.rs`, so `admit`, `adopt`, `release_stale_holds` all pass it): `late_verdict` with `has_row` from manifest or register, `retired_since` from `retirements`, `read_before` true for a released hold. `late` → held and shown, in a list of its own that is **never released by time**: `release_stale_holds` adopts stale holds after `holdReleaseSeconds`, which would bring a deleted file back; only a person releases a late hold. `retired` → refused and audited.
- `refuse_retired_puts` / `refuseRetiredPuts`: the `new-path` admission of `retired_put_verdict` goes. `publish_new_paths` / `publishNewPathsV1` of a retired machine publishes nothing (decision, see premises). `newPathPutVerdictV1` and `new_path_put_verdict` keep `tombstone` for rows not yet forgotten.
- Publish pass and `🏛️reassert`: no change; `store_head` from the own path journal (`📮️publish`, `base.is_none() && manifest.get(path).is_none()`) must ignore a journal delete at or before `forgotten`.
- Join (`rebaseline_joining`, `🔬️compare` `sweep_step`): `local_verdict` before publishing a local-only file; `hold` → listed, file untouched.

## 6. Snapshot and jump
- `📸️snapshot` `write_snapshot` / `writeSnapshotV1`: parameter `forgotten`; skip delete rows at or before it; delete `TOMBSTONE_LIFETIME_MS`, `expired_tombstone`, `expired_horizon` and their twins and tests (`📒️journal/🧪️tests`, `🛢️blobs.rs`). Write `forgotten` **before** `cursors`: `read_snapshot_cursors` parses the tail.
- `read_one` / `readNewestSnapshotV1`: accept the optional member (schema `SnapshotForgotten`), return it.
- `🧮️operations` `snapshot_of` / `snapshotV1` and `fold_store` / `foldStoreV1`: fold pending forgets of the journals they read, pass the mark.
- `seed_step`, `jump_step` (`⚙️engine/🧾️proof`) and `adoptSnapshot`: with the snapshot's `forgotten`, for every register row it lacks call `jump_verdict` **before** the refold publishes anything; `lost` uses the existing lost/ keeper; drop manifest-only rows, queue entries and holds of those paths at or before the mark; take `forgotten` as own. Replace the 90-day conversion of `adoptSnapshot`.
- A returning retired machine runs this jump before its first publish.

## 7. Compaction
`🗜️compaction` needs no rule change: it retires by attested cursors, and a `forget` is an ordinary journal line. `plan_retirement` must keep requiring a snapshot newer than the retired segment, so a jumper gets `forgotten`.

## 8. Daemon turn
`🏃️daemon/🛡️fleet` or the duty thread, beside the attestation (store reads, never on the loop thread): at most once per `intervalMilliseconds`, build `origins` (id, retired, journal end from the flat heads, attestation), call `forgettable`, then `may_issue` with the count of delete rows at or before `through`; `issue` → append through the normal append door. Two issuers are harmless (the higher mark wins).

## 9. Status text, English and German
Table in `🪦️expiry/🧬️schema` `Texts` (unattested, silent, old-code, unread, late, retired, hold). When wired, move it to the status crate's `📖️texts/🔣️.json` per `clear-messages-fault-contract.md`: faults `status.expiry.unattested|silent|old-code|unread` with `{origin}`, `replica.expiry.late|retired|hold` with `{path}`. The `{origin}` / `{path}` placeholders and the table entries are **not written yet**.

## 10. Not decided here
Attestation level (§2); removal of "retired publishes new paths" (§5); retirement intervals for joiners.

## 11. "Deleted and forgotten" or "never known" (drift repair)
The case: a register row without a manifest row. The function is `jump_verdict` (`🔁️replica/🪦️expiry/🦀️.rs`), in TypeScript `jumpVerdictV1`, called with `in_snapshot` = the manifest has the row (here `false`). No new function is needed.

Ask only while `manifest_settled()` is true (no refold, seed, jump or journal gap).

| Register row | Verdict | Meaning |
|---|---|---|
| `hlc > forgotten`, or `forgotten` empty | `keep` | **not** an expired deletion: a delete follows its put, and every forgotten delete is at or before the mark, so this row cannot belong to one |
| `hlc <= forgotten`, delete row or file absent | `drop` | deleted and forgotten |
| `hlc <= forgotten`, file equals the row | `lost` | deleted and forgotten: keep the bytes under `lost/`, remove the file |
| `hlc <= forgotten`, file changed | `publish` | deleted and forgotten, then edited here: publish as new |

Why the mark decides: a put at or before the mark was read by every member before the mark could reach it, so the manifest held it or a newer row; only a delete plus forgetting removes it. Limits of this argument: it does not cover a row for this machine's own publish that others refused (retired origin), or a held late event; `shared = false` paths answer `keep`. `keep` alone does not say "never known", only "not forgotten": whether the fleet ever had it then follows from the journals. A newly seeded store starts with an empty mark, so nothing counts as forgotten there.

## An older held put counts as a row (23 Dec, model seeds 18238 and 10896)
`Late.has_row` must be true when the replica has a row, **or a held put of the path waits whose hlc is older than the incoming event**. Both halves are needed, each with a fixed case in `🎲️model.py`:
- Seed 18238 (16 steps, broken rule `held-put-unknown`): a machine holding the first put of a path refused another origin's newer old put as "late" while the others took it, so the winning event differed between machines. Rule fault.
- Seed 10896 (11 steps, broken rule `held-put-any-age`): counting any held put lets a path written again (held, newer than the event) admit a stale put from before the forgotten delete. My first repair had this fault; the long run found it.
The verdict functions do not change, only what the caller passes.

## A delete row stays while it is still read (model rule `readers-ignored`)
The condition is needed: a delete that was read and attested but not yet applied still has its file and its register row. Forgetting it then publishes the file again. Directed run in the model: `FIXED["unapplied-delete"]`. No random schedule reached it (attest and issue between read and apply).
