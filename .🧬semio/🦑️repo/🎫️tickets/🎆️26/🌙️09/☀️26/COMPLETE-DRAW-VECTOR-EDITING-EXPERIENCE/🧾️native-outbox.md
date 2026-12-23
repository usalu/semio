# 🧾️ Native hub outbox that survives a restart

Status: module, schema, fixture and tests are written and **not mounted, not compiled, not run** (`rustfmt` is not installed for either toolchain here either). No existing Rust or Cargo file was edited. Only the Python oracle ran, once in update mode to derive the fixture bytes and once in check mode (exit 0).

Paths below are relative to `🧰️framework/`. `SYNC` = `🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync`, `ACTOR` = `SYNC/🖥️native/🎭️actor`.

## 1. What existed

| Candidate | Where | Verdict |
|---|---|---|
| **Framework event log** (`semio-framework-event-log`) | `🔨️modules/📁️filesystem/📜️event-log/🦀️.rs`: `LogStore::open` :388, `commit` :442 (one command = one CRC-32 frame, under an exclusive process lock), torn-tail truncation in `replay` :296, `compact` :471 with seal and atomic rename; frame codec `🧾️frame/🦀️.rs`; schema `🧬️schema/🔣️.json`; used by `🛢️db/🗄️storage/📜️log` and `🪶️sqlite` | **Reused.** It already gives checksums, torn-record recovery, several processes, atomic batches, progress and cancellation. |
| db WAL | `🛢️db/📝️wal/🧾️log` | Hub/database authority WAL (segment chain, writer fence, its own storage drivers). Too heavy for a client queue. |
| Folder event log | `SYNC/🖥️native/📥️lifted/🔄️sync/🦀️.rs` (`SEMIOEL1`, :40) | Lives in the folder, which may be shared between machines; FNV checksum; document/blob events only. An outbox there would make other machines resend. |
| Replica journal, storage journal, folder-watch journal | `🦑️repo/…/🤝️shared-worktree/📒️journal`, `🏃️process/…/📜️journal`, `📁️filesystem/👀️folder-watch/📜️history/📒️journal` | Domain specific. |

The in-memory outbox: fields `ACTOR/🔌️actor-socket-types-…/🦀️.rs:205-206`, `queue_outbox` `ACTOR/🔗️actor-hub-link-and-bootstrap/🦀️.rs:27`. The close path drains for 2 s (`ARTIFACT_CLOSE_OUTBOX_DRAIN`) and then drops it.

## 2. Added

`SYNC/📤️hub-outbox/`
- `🦀️.rs`: `HubOutbox` (`open`, `hold`, `release`, `discard`, `pending`, `usage`, `claim_replay`, `set_aside`), `OutboxScope`, `OutboxLimits`, `OutboxError` (en/de).
- `🧬️schema/🔣️.json`: tables, keys, bounds, file names.
- `🧪️tests/🧫️fixtures/🔣️.json`: envelopes, steps, expected frame bytes and pending ids.
- `🧪️tests/🐍️.py`: independent encoder (zlib CRC-32, own envelope wire encoding) that derives the fixture.
- `🧪️tests/🦀️.rs`: exact bytes per step; a cut at **every byte** (so every record boundary), each followed by a write and reopen; damaged last and middle frame; bounds; two holders and the claim; foreign scope; compaction; SQLite (`rusqlite`) as a model of order and membership.

## 3. Record format

Event-log file: 32 byte header (`SEMIOLOG`, version, generation, CRC), then frames `u32 length | u32 CRC-32 | u32 event count | events`. An event is `op, table, flags, u16 key length, u64 aux, u32 value length, key, value`, little-endian.

| Record | Table | Key | Aux | Value |
|---|---|---|---|---|
| scope | 0 | `scope` | 0 | `spaceId \0 documentId` (a file of another document is refused) |
| pending mutation | 1 | mutation id | sequence (resend order) | `encode_envelopes` of exactly one envelope |

File: `<device state directory>/<sha256(scope), 32 hex>.outbox`, with `.lock` and `.sender` sidecars. The directory must be per device, never the document folder. An envelope the wire decoder would refuse (over 256 KiB or an id over 256 bytes) is rejected at `hold` (`Unreadable`), so no unreadable record is ever written.

## 4. Durability and cost

- `hold` returns after the frame is written and `sync_data` returned. On Apple, Rust's `sync_data` is `F_FULLFSYNC` (from std's implementation, not checked in this toolchain's source).
- **Measured** on this Mac (200 appends of 600 bytes, Python `fcntl`, load average about 10): `F_FULLFSYNC` median 4.2 ms, p95 5.5 ms, max 18.6 ms; plain `fsync` 0.02 ms.
- **Estimated, not measured**: one edit costs two syncs (`hold`, then `release` on Ack), about 8 to 10 ms of blocking I/O on macOS. Linux and Windows are not measured. `open` replays the whole file: well under 100 ms at the bound (estimate).
- Policy: sync every `hold`. A lost `release` only causes a resend, so if the second sync shows up in profiles, the event log can get a per-commit sync option; today `Options.sync` is per store.
- The sync blocks the actor turn. Hold one backbone message as one group, never envelope by envelope.

## 5. Recovery

| Damage | Result |
|---|---|
| Cut anywhere in the last frame | The frame is truncated at open; all earlier frames stay; that group is absent as a whole. |
| Cut inside the 32 byte header (crash while creating) | The outbox truncates the file to empty under the log lock (`repair_unborn`); the event log alone would answer `Foreign` forever. |
| Bit damage in the last frame | Same as a cut: silently dropped. |
| Bit damage earlier | `Corrupt`; nothing is guessed. `set_aside` renames the file to `.corrupt-<n>` and a fresh one starts. |
| A damaged **length** field earlier that points past the end | The event log reads it as a torn tail and truncates **everything after it** silently. Property of the shared log; fix there if unacceptable (a header checksum on the length). |

## 6. Bound

Default 10 000 mutations or 32 MiB of records (`OutboxLimits`). A group that would pass the bound is refused whole (`Full`), nothing already held is evicted, and the app keeps working with the edit in memory. To mount: the actor reports sync write failure `hub-outbox-full`, `persisted` stays false, and the shell shows `OutboxError::message(language)` (en/de) until Acks make room. Dead bytes are compacted after `release` once they exceed both the live bytes and 1 MiB.

## 7. Several windows and processes

- One process: `ArtifactHost` already shares one actor per document key.
- Several processes: the same file; every write refreshes and runs under the log lock; `hold` and `release` are idempotent by mutation id.
- Recovered backlog is resent only by the holder of `claim_replay()` (an OS lock on `.sender`, freed when a process dies). Keep the claim for the actor's lifetime. Each window still sends its own new edits.
- `discard` clears the file for all holders. Another window that already has those envelopes in memory can still send them; see the risk table.

## 8. Atomic groups

One `hold` call is one frame: after any crash all of it is there or none. Sequence numbers keep a group contiguous, and the actor resends the whole backlog as one batch, so `transaction` groups stay together. A batch over the hub's limits must be split **between** transactions (not handled by this module or by today's `flush_outbox`). One `release` (an Ack of a batch) is also one frame.

## 9. Removal

| Event | Call |
|---|---|
| Ack `Accepted` | `release(ids of the batch)` |
| Commands frame carries the operation (`settle_committed_envelopes`) | `release(ids of settled)` |
| `Transformed` / `Rejected` (`withdraw_refused`) | `release(ids of the withdrawal closure)` after `persist_retraction` |
| Reseed finds it in the baseline | `release(known ids)` |
| Close and discard | `discard()`, then `persist_retraction(returned ids)` so the folder does not keep edits that will never be sent |

Plain close (`Detach`) releases nothing.

## 10. Mounting, once the tree compiles

1. New `SYNC/📤️hub-outbox/📦️packages/🦀️rust/Cargo.toml` (`semio-os-store-sync-outbox`, `[lib] path = "../../🦀️.rs"`, the usual `package.metadata.semio` block and `📋️project.json`), its own crate so the native crate's 4000 line boundary is not pushed. Dependencies: `semio-framework-event-log`, `semio-framework-hash`, `semio-os-spr`; dev: `serde_json`, `rusqlite = { version = "=0.38.0", features = ["bundled"] }`. Native only.
2. `🧰️framework/Cargo.toml` near line 826: add the member. `SYNC/🖥️native/📦️packages/🦀️rust/Cargo.toml`: add it under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`.
3. `ACTOR/🏠️native-artifact-host/🦀️.rs`: the host takes a device state directory from the shell (new field and setter) and passes it through `spawn_actor` (`ACTOR/⏲️…/🦀️.rs:328-343`) to `ArtifactActor::new`.
4. `ACTOR/🔌️…/🦀️.rs` beside :206: add `hub_outbox: Option<HubOutbox>`, `replay_claim: Option<ReplayClaim>`, `hub_outbox_fault: Option<OutboxError>`. Initialise in `ACTOR/🎬️…/🦀️.rs:75`; open only when a Hub binding exists.
5. **Hold before anything else**: in `ACTOR/🎬️…/🦀️.rs`, call `hold` *before* `persist_operations` in the `LocalMutations`, `DocumentBackbone` and `relay_one_backbone` paths (around :378, :400, :445). This also covers edits sent immediately (`pending_batches`). Held-first means a crash leaves the outbox ahead of the folder, never behind.
6. **Restore** in `setup` (:332): when `claim_replay` succeeds, `pending()` → `queue_outbox`, `note_authored_envelopes(&mut self.applied_op_ids, …)`, `persist_operations` for those the folder lacks, and hand them to the store with `ArtifactEvent::RemoteMutations` (or the document backbone, as `deliver_remote_operations` does).
7. **Resend only after catch-up**: `flush_outbox` is reached from `Welcome`/`None` (`📨️…:18`), `finish_catchup_if_ready` (`🔗️…:94`) and `ServerFrame::Session` (`📨️…:124`). Gate the recovered backlog on "Welcome seen and tail settled", so `Session` cannot send it first.
8. **Release**: `📨️…:75` (settled), :135-163 (`handle_ack`), :169-182 (`withdraw_refused`), `🎬️…:138` (reseed).
9. **Status**: `📨️…:278` `status()` adds the outbox fault to `write_failure`; en/de strings beside the other sync failure strings.
10. **Discard**: add `ArtifactActorMsg::Discard` (`SYNC/🗄️persistence-binding-actor-config-and-messages/🦀️.rs`, plus its arms in `artifact_actor_message_bytes` and the wasm actor); send it before `Detach` where `CLOSE_DISCARD_ACTION_ID` is approved (`🐚️Shell/…/🎯️dispatch-action/🦀️.rs:103`) and in the React close guard's native bridge.

### Open question to settle before step 7

`settle_committed_envelopes` documents that the hub **refuses a resend of a committed operation** as replayed (ticket 26/09/23, run s13b). The database engine instead skips an already applied id with equal diff, inverse and dependencies (`🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs`, `submit`). If any hub layer still rejects, `handle_ack` would withdraw a committed edit after a restart. Reproduce with a real hub: commit, drop the Ack, restart, resend. Until then treat a "replayed" refusal of a **recovered** batch as settled, not as a withdrawal. It also depends on the restarted actor's hello frontier whether the tail contains those operations at all.

## 11. Residual risks (with the plan mounted)

| Event | What is lost | What the user sees |
|---|---|---|
| Crash between the edit and the return of `hold` (about 5 ms) | That edit group | The edit is missing after restart |
| Today, until mounted: restart with unacknowledged edits | All of them, for the hub | They remain in the folder; collaborators never get them; nothing is shown |
| Bound reached, then the app closes offline | Edits beyond the bound, for the hub | Warning while running; after restart nothing marks which edits |
| Disk full or I/O error in `hold` | Protection of that group | Sync write failure; editing continues |
| Damaged middle frame | The whole backlog until recovered from `.corrupt-<n>` by hand | Error; no in-app import |
| Damaged length field mid-file, or damaged last frame | That frame and all after it | Nothing (silent) |
| Failed sync whose bytes still reached the file | Nothing; a refused group may reappear | An error, then the edit is sent anyway |
| Hub refuses a resend as replayed (open question) | The edit locally until catch-up returns it | A conflict message and the edit disappearing |
| Discard in one window while another holds the edits | Nothing; they may still be sent | Discarded edits show up for others |
| Process A alive with the claim, process B crashes | Nothing; B's records wait until A next restores or restarts | Delay with no notice |
| State directory deleted, or the document opened on another device | Unacknowledged edits for the hub | Nothing |
| Browser (wasm and React actors) | Out of scope: their outboxes stay in memory | As today |
