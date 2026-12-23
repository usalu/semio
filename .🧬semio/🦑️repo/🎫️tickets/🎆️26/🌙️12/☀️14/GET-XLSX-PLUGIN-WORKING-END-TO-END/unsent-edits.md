# 📤️ Unsent edits survive restart, crash and power loss (every plugin) — 2026-12-23, read-only

Second half of `shared-folder.md`: one stage, one record format, one layout. All findings are **from reading** unless marked *measured*.

## Answer

- **The requirement is not met anywhere.** Native wgpu and wasm keep the outbox in memory. React keeps an IndexedDB outbox, but writes it after the edit is shown, only for signed-in hub and folder documents, and sends it only when that document is opened again.
- **Worse than unsent:** (1) native folder + hub: after a restart the hub baseline is written over the folder's unsent edits, and the empty memory outbox never sends them; (2) documents with no space and no folder are stored nowhere; (3) edits of composed members are rejected by every sync actor and reach disk only inside a React full-archive folder save.
- **Fix:** every host keeps a **local replica directory** with exactly the shared-folder layout. The replica is journal and outbox: own records are appended and flushed; "acknowledged" is a local mark; "sent" is not recorded (resend is idempotent by operation id). The shared folder is one more destination that receives sealed segments.
- **Promise:** "saved" is shown only after the flush returns. *Measured* here: median 4 ms, p95 5 ms. No disk allows a hard bound; after **1 s** the interface says "not yet saved".

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `W` = `M/🏪️store/👷️worker`, `N` = `M/🏪️store/🔄️sync/🖥️native/🎭️actor`, `E` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`.

## 1. Today

| Setup | Edit durable | Survives close / crash / power | Sent again | Loss or duplicate |
|---|---|---|---|---|
| Native, hub only | never (`N/🎬️actor-construction…:84` memory `Vec`; `persist_operations` returns without folder) | none. Close drains 2 s if linked (`:201`, `N/🔌️actor-socket…:263`), else drops **silently** | requeue inside one process only (`N/🔗️actor-hub-link…`) | all unsent on exit; status `pending_mutations` omits the outbox (`N/📨️…delivery:280`) |
| Native, folder | per batch: whole archive appended, `sync_data` (`N/📁️…folder…:180,223`) | yes, if the write succeeded; a refused write is held in memory | nothing to send | `shared-folder.md` §1; member edits keep the stale `members` |
| Native, folder + hub | as folder | **no**: setup reads the folder, then the hub pair is committed over it (`N/🎬️…:157-177`, `install_artifact_bootstrap` in `N/🔗️…`) | **never** (outbox empty after restart) | **unsent edits disappear** (old records stay in the log until compaction) |
| Native/any, no space, no folder | never (`E/🏛️ShellHost/🧭️opening/🟦️.ts:45`; wgpu `default_persistence_bindings` → `[]`) | no | – | everything |
| React, hub, signed in | IndexedDB, `durability: strict`, asynchronous after the program applied it (`W/📮️hub-outbox/🟦️.ts:201`, `🗄️durable/🟦️.ts:77`) | committed rows yes; the not-yet-committed ones no | on next **open of that document** after `Welcome` (`🔁️restore:85-95`); dead writers' rows, dependency order, each edit alone | nothing drains unopened documents; rows without a transaction id go one per batch |
| React, hub, no session | none (`🔁️restore:92` → `edit-not-stored`). A space document cannot even be opened (`opening:46`) | no | – | all |
| React, folder (dev route only) | IndexedDB under user `"local"` (`🔁️restore:100`) + whole-archive PUT, server fsyncs | yes | restored into the program after the first folder read | `shared-folder.md` §1; rows visible to every account of the profile |
| wgpu browser (wasm actor) | never (in-memory outbox, `M/🏪️store/🔄️sync/🌐️wasm/🎭️actor`) | no | in-process only | all |
| Worker memory caps | 2 000 pending ops; 64 messages / 1 MiB retained (`W/♻️artifact-lifecycle:129-132`, `📡️replication/🟦️.ts:198`) | – | – | beyond that, edits are refused (`local.backbone-capacity`) |

| Topic | Fact |
|---|---|
| Resend | The hub dedupes by operation id and answers `AlreadyApplied` when diff, inverse, dependencies, line, target match; actor and clock are ignored (`M/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline:7`). The comment `W/🧮️hub-ack:104` ("refuses … replayed") contradicts it. |
| Ids | Entropy per store instance (`M/🏪️store/🏗️initialization/🏃️runtime/📥️lifted/🧾️document:7`); unique across restarts, preserved by every outbox. |
| Actor | Signed-in hub actor is **stable**: HMAC of space, account, session kind, device (`🌎️hub/🏗️bootstrap/🔑️access-grants/🧱️types:71`). Otherwise `client-<random>` per tab (`E/…/🪪️identity-and-directory-state:56-58`); share links get a new one per grant. Native folder HLC word = hash of the actor string (`N/🎬️…:44`). |
| Refused by hub | Row deleted from disk and edit withdrawn (intended; keep). |
| Close / reload | React: `beforeunload` + close dialog while not "saved"; browsers do not fire it reliably, mobile often not at all. wgpu: dialog for the **current** document only. |
| Browser limits | Chrome 60 % of disk per origin; Firefox best-effort min(10 % disk, 10 GiB); Safari ≈60 %, deletes script storage after 7 days without interaction; best-effort origins are evicted **whole**; private mode deletes at the end ([MDN quotas](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria)). `persist()` is asked once, at the first pending edit. Quota error → retry with backoff + `edit-not-stored`. |
| Media | The durable writer can pin blobs (`DurableEdit.blobs`) but no caller passes any. Browser guest blobs are pinned per plugin (no release found). Native folder copies blobs before the log (`N/📁️…:375`), the to-do list is memory only. Native hub refuses such edits (`local.blob-unsupported`, `:355`). Browser upload of media to the hub was **not traced**. |
| Dead code | `M/🏪️store/🔄️sync/📤️hub-outbox` has no `mod` and no dependency edge: it is never compiled. Delete it. |

## 2. One mechanism

```
replica (native: non-roaming per-user data dir; browser: IndexedDB, same path strings as keys)
replicas/<user32>/<doc32>/
  doc.json                      space, document, schema, hub origin + actor, folder path
  genesis-<h32>.pack            verified baseline
  a/<author32>/<writer32>.open  append-only, one locked writer
  a/<author32>/<h32>.seg        sealed, content-named
  a/<author32>/<writer32>.marks local only: acked | published | refused(reason)
  blobs/<aa>/<hash>             BlobFolder
shared folder  X.semio-doc/     genesis, a/<author>/<h>.seg, blobs  (never .open, .marks)
```

| Item | Rule |
|---|---|
| File = records | header (`shared-folder.md` §4) + framed records `len, crc32, body`. Reuse frame/backing code of `📁️filesystem/📜️event-log`. |
| Record | `ops`: list of lanes `{owner, slot, childId, envelopes}` + blob hashes; `genesis`: lane, reference, pack. **One gesture = one record**, so it is whole or absent; G's `{edit}#{pos}/{n}` guards the wire. |
| Write order | blobs (flushed) → record appended → flush → then publish/send. The program shows the edit at once; status leaves "saving" only after flush. |
| Sealing | `.open` → `.seg` by rename at 1 MiB, on close, on recovery; with a folder binding, **every** commit seals (folder publishes immutable files: stage + rename + directory sync). |
| Sent / acknowledged | Sent: memory only. Acked: `marks` from hub `Ack` or from the operation appearing in a hub `Commands` tail; published: after the folder rename. A lost mark only causes a resend. Marks are not flushed on their own. |
| Outbox | own-user `ops` records − marks, per destination, in dependency order then write order. |
| Who sends | one holder of `send.lock` (Web Lock) per user+document sends **all** writers' records. Per-window queues can send B-dependent edits of A before B's, which the hub refuses for good. Writers only append and notify. |
| Many windows / processes | no document lock: each writer has its own `.open` (file lock / Web Lock). A free lock = dead writer: the next one seals its file. Without Web Locks: never compact, resends are harmless. |
| Torn tail | a failing length/crc at the end of `.open` is ignored; only the lock holder truncates. In the middle: stop, keep the file aside, report. Sealed files are verified by hash, never repaired. |
| Group commit | no timer: one flush in flight; everything arriving meanwhile goes into the next. |
| Flush | Rust `File::sync_data`: on Apple `F_FULLFSYNC` (checked in the pinned toolchain `sys/fs/unix.rs:1449-1456`), Linux `fdatasync` plus directory fsync after create/rename ([fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html)), Windows `FlushFileBuffers` (documented as inefficient per write, hence group commit). Browser: IndexedDB `durability: "strict"` in one transaction. |
| Numbers | *Measured* (this Mac, 2 KiB append, n=60, load 8): `F_FULLFSYNC` median 4.0, p95 5.2, max 6.6 ms; plain `fsync` 0.03 ms but [does not flush the drive cache](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fsync.2.html). Vendors publish no latency figures; Windows, Linux, browsers not measured. |
| After restart | author = installation id (§3 there); envelope actor = the hub actor kept in `doc.json`, instances are created under it, so undo stays yours; folder/neither actor = author id; HLC word random, clock merged from the journal. |
| Resend without opening | at app start, a plugin-less drain for every replica with unmarked records (envelopes are opaque). |
| Hub baseline | a received pair **never** replaces own unmarked records; they are replayed on top. |
| Retention | unmarked: never deleted. Acked for hub: delete once a flushed local baseline contains them. Folder: once the segment is verified there. Neither: the replica **is** the document, merge segments only. Compaction: write merged segment → flush → then delete (duplicates dedupe). |
| Privacy | partition per signed-in user; another account never reads or sends it. Files 0600/0700; no encryption at rest (a key stored beside the data protects nothing). Sign-out: acked cache deleted; unsent: "keep on this device" or "discard", default keep. |
| Disk full / refused | record stays in memory, status "not saved", retry with backoff; never drop. |

This changes one point of `shared-folder.md`: locally a writer appends to an open segment; only the shared folder is immutable-only. Same codec and reader.

## 3. Kill points

| Killed during | Expected state after start | Why nothing doubles |
|---|---|---|
| edit → before append/flush | edit absent or whole; the interface never said "saved" | not sent before flush |
| append (torn) | last record ignored, then truncated | crc; record is the gesture |
| flush → send | present, unmarked → sent once | – |
| send → ack, or ack → mark flushed | present, unmarked → sent again | hub `AlreadyApplied` by id; a fold by id is a set union |
| folder stage → rename | stage file ignored, published again | content name |
| folder rename → mark | publish finds the name, only marks | idempotent |
| compaction before delete / between deletes | old and merged segment both present | reader dedupes by id; delete only after the flush |
| seal rename | `.open` or `.seg`, never both half | atomic rename |
| startup replay / recovery / drain | replay is read-only; recovery only seals; restart from the same files | every step repeatable |
| second process starts meanwhile | it sees locks held, only appends | one sender |

## 4. "Closing is safe"

`safe` = this window has no record awaiting flush, no half-assembled atomic part, no uncommitted input, **and** storage is durable (native; browser with IndexedDB and either `persisted()` or nothing unsent). Draft text in a field must be committed first. Hub/folder reachability does not matter. Note: today's labels use "Sie" (`E/🛠️ShellHelpers/💾️saved-state`, texts in `shared-folder.md` §5); all move to "du". `{n} = 1` needs its singular form.

| State | en | de |
|---|---|---|
| flushing > 1 s | Still saving. Keep this open. | Wird noch gespeichert. Lass das Fenster offen. |
| safe, all acked | Saved. You can close. | Gespeichert. Du kannst schließen. |
| safe, unsent, hub | Saved on this device; {n} changes not sent yet. You can close: they are sent the next time semio runs here. | Auf diesem Gerät gespeichert, {n} Änderungen noch nicht gesendet. Du kannst schließen: Sie werden gesendet, sobald semio hier wieder läuft. |
| safe, folder unwritten | Saved on this device, not yet in the folder. You can close. | Auf diesem Gerät gespeichert, noch nicht im Ordner. Du kannst schließen. |
| browser not persistent, unsent | This browser may delete what is stored here. Keep this open until your changes are sent. | Dieser Browser kann hier Gespeichertes löschen. Lass das Fenster offen, bis deine Änderungen gesendet sind. |
| cannot store | Your change could not be saved on this device. Keep this open. | Deine Änderung konnte auf diesem Gerät nicht gespeichert werden. Lass das Fenster offen. |

"Sent" for a folder means "written to the folder", not "arrived at others". In the browser "sent the next time" requires signing in again as the same account.

## 5. Composed documents

| Question | Answer |
|---|---|
| Who (`#[child]` slots) | writer, equation, wfc 3d, flow, gis terrain + map, presentation, shooting, sequence, program, process3d, wires, forms, layout, cad, din18599, playbook, procedure, energy model, rewriting, jack, dag, stdio semio, puzzle 5d, block 3d, curation. **XLSX: none.** |
| Persisted today | each member is its own store with its own history; saved only as `members[].envelope_pack` in the full archive (`M/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root`). Only React folder sends that archive; I found no native/wgpu/MCP sender. |
| Live lane | `BackboneMessage::Member` exists (`…🗑️store-wire-scratch…:78`) but the TS worker throws ("mutations required"), native (`N/🎬️…:464`) and wasm refuse it. `announce_member_tail_edits` sends only the tail edit (`…🚪️ingress:387`). |
| Format needs | lane address per envelope batch, `genesis` record per member (with reference and owner), **all** member events including history transitions, and one record for a gesture spanning parent and members. |

## 6. Build plan (after stage G; no compatibility path; old classes deleted)

| # | Step (folder half from `shared-folder.md` §6 merged) | Files |
|---|---|---|
| 0 | Fixtures + Python model: drive simulator **and** crash simulator (durable bytes vs unflushed tail, cut at every byte and every step, two clients, hub with id dedupe) computing expected state itself | new `M/🏪️store/📂️replica/{🧬️schema,🧪️tests,🧫️fixtures}` |
| 1 | Identity (sf 1) | as there |
| 2 | Record/segment codec, union reader, marks, outbox query; rs + ts | `📂️replica`; delete `📤️hub-outbox` |
| 3 | Native replica: append, group commit, seal, recover, claim, compact; then actor: journal before relay, outbox from replica, baseline keeps own records, plugin-less drain, "neither" gets a replica | `N/*`, sync `🦀️.rs`, wgpu `📂️doc-open` |
| 4 | Folder = publish/scan of segments (sf 3, 4); export/import | `N/📁️…`, endpoint, MCP, space runner |
| 5 | Browser: IndexedDB segment store replaces `semio-outbox`; drain at start; folder route takes segments (sf 5); wasm actor uses a host storage port or stays refused-with-notice | `W/📮️hub-outbox/*`, `📁️folder`, `🛑️session-teardown`, dev plugin |
| 6 | Member lanes end to end | store wire, three actors, TS worker, `🪆️children` |
| 7 | States and §4 texts in both renderers, sign-out choice, close guard for all open documents (sf 6) | `💾️saved-state`, `🚪️close-guard`, wgpu shell vocabulary, status event |

**Overlap with G** (in its `stage.json`): sync `🦀️.rs`, native actor files (folder, endpoint, construction, hub frames, hub link, mod), wasm actor, `W/📮️hub-outbox/{🟦️,✂️batch-cut}`, `W/🛰️hub-relay`, `W/🧮️hub-ack`, `📡️spr`, `📡️replication/🔗️causal`, plugin instance emit/dispatch, ShellHost. G lands first.

**Laws** (model, rs, ts): (1) after a crash at any point every edit shown as saved is present; (2) every present unmarked edit reaches the destination exactly once in effect; (3) a gesture is all or nothing; (4) order respects dependencies with two clients and two windows; (5) undo after restart takes only own edits; (6) a hub baseline never removes unmarked records; (7) compaction at any cut loses nothing; (8) another user's partition is never read or sent; (9) "safe" is never true with an unflushed record; (10) folder laws of `shared-folder.md` on the same reader.

**Decide:** (a) open-segment-locally (recommended) or immutable files everywhere; (b) is opening a **hub** document offline in scope — it needs the verified plugin target and lease cached, not only the data; this plan stores the data and drains, but does not promise offline opening; (c) sign-out default keep vs discard; (d) non-persistent browsers: warning (recommended) or ask to install/persist first.

## Doubts

1. Nothing was run except the flush timing; data-loss paths (native folder + hub overwrite, member rejection) need a failing test first. Another actor path might send member archives.
2. Member lanes are the largest and least understood part; whether the hub admits them end to end (it has a member query and replay lane) was not traced, and G does not group across stores.
3. Every "whole archive" input (import, checkpoint, rebootstrap) must become records or a new genesis; not enumerated.
4. The hub keeps dedupe by applied id; behaviour after hub-side log compaction was not checked.
5. Restored non-exact TS rows get a new timestamp on every send, so their order may differ from the local one; records must store the exact wire envelope.
6. Seal-per-commit with a folder creates many files while typing; needs the compaction threshold measured, also with Windows virus scanners.
