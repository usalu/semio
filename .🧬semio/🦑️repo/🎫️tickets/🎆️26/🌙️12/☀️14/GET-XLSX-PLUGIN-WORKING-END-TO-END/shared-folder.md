# 📂️ Documents in a shared folder without a hub (every plugin) — 2026-12-23, read-only

## Answer

- **The fault is large.** A shared folder keeps **all its documents in one file**, `.semio/events.semio`, and every save appends the **whole** document archive to it. Two people saving (even two *different* documents in one folder) collide; one side's work is dropped from the folder. If the loser's app is closed when the sync service resolves the clash, it is dropped **silently**.
- **Identity:** native wgpu program instances are all `local`, so Ctrl+Z takes the other person's latest edit. React web differs from the brief: each tab is `client-<random>`, so nobody's undo collides, but after a reload you cannot undo your own edits.
- **Recommendation:** one directory per document; immutable, content-named **segment files per author**; no file is ever written twice by anyone; readers take the union and fold it in the store's existing `(hlc, id)` order. A stable per-installation author id. No lock, no CRDT, no merge of files.
- **Order:** stage G first, then this, alone. It edits the same sync actor and wire files.

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/`. `ACT` = `🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs` (live line numbers; G edits this file), `LOG` = `🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs`, `WEB` = `🏪️store/👷️worker/📁️folder/`. All findings are **from reading**; nothing was run.

## 1. What happens today

**Setups.** Native and MCP: `PersistenceBinding::Folder` → `events.semio` (a `file://` binding is turned into its parent folder, wgpu `🪝️window-actions/🎬️shell-actions/🦀️.rs:25`). A second endpoint (`<id>.<ext>.pack/.spr/.ops/.dsl.archive.semio`, five files, not atomic as a set, no inter-process lock) is chosen when the folder path has an extension (`ACT:325`), so a *directory* named `Plan v2.1` takes it. Browser: **no File System Access API**; folder documents exist only through the Vite dev server route `/semio-backbone` (`🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/`).

| Path | Behaviour |
|---|---|
| Write, native | op → decode spr → append `HistoryEdit` → re-encode → whole archive appended as one record (`ACT:223`, `LOG:408`), after a re-read probe (`ACT:17-32`). Locks are process mutex + `flock` (`LOG:95`, `🧹️compaction.rs` `lock_current`): one machine only. |
| Write, web | whole archive encoded by the program → GET compare → PUT (`WEB ✍️write/🟦️.ts:85-90`); gap between them. The TS appender (`📜️event-log/🟦️.ts:230`) takes **no lock**. |
| Torn tail | the next append truncates an incomplete last record (`LOG:222`, TS `:259`), which may be another machine's record still arriving (SMB). |
| Compaction | rewrite + rename once superseded > max(live, 1 MiB); the drive re-uploads the whole file. |
| Read, native | directory watcher (size + mtime, not recursive) → `handle_external_change` (`ACT:249`): only new ids → ingest the operations; any id we knew is missing → **reload the whole document from the folder** (`ACT:309`). |
| Read, web | SSE + sanity poll; any foreign archive **replaces** the document, no per-operation merge (`WEB 🟦️.ts:95-102`). |

| When operations are lost | Seen by user | Where |
|---|---|---|
| Sync service gets two versions of `events.semio`: keeps one, renames the other (`… conflicted copy`, `… 2`, `-HOST`). Only `events.semio` is read (`LOG:135`). | Running loser: warning `externalHistoryReplaced`, its operations leave memory too. Closed loser: **nothing**. Winner: nothing. | `ACT:287-314` |
| Same, users on two different documents of one folder | same | one log per folder |
| Other writer's change lands before our next save (window ≥ watcher poll + 200 ms debounce) | `externalDivergence`; the edit stays in memory and **never** becomes writable again, the folder never returns to what we held. Lost on close. | `ACT:32, 90, 145, 256` |
| Web: change arrives while anything is unsaved | same dead end (`external-divergence`) | `WEB 🟦️.ts:96` |
| Both pass the probe, then both write (SMB, or two web servers) | nothing | probe is not atomic |

Also lossy without any clash: the spr projection drops `observed`, `target`, `references` (`🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:157-180, 204`), so folder edits **can never be graded as concurrent conflicts**. Undo: `edit_is_local` compares the actor string (`🏪️store/⚙️engine/🧱️store-components/…/📒️store-log-operations/🦀️.rs:621`, G tree); `"local"` is passed at wgpu `…/🏊️kernel-pool/🧩️app-lifecycle-and-realm-close/🦀️.rs:166`, wgpu `🌉️ProgramBridge/…/📡️js-calls-and-operation-publications/🦀️.rs:295`, `🏃️run/🧠️wasmtime-node-host/🦀️.rs:719`, and the React default `currentPluginRuntimeActor` (`🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:54`). The wgpu sync channel is labelled `wgpu-<instance>` without an identity; MCP uses `agent:<principal>@folder`.

## 2. What the store already offers

| Goal | Exists | Missing |
|---|---|---|
| 1 authors | actor injected at instance open and in `ArtifactActorConfig`; the fold refuses undo/redo of another author's operation (`HistoryFold.refused`, `📡️replication/🔗️causal/🔀️transition/🦀️.rs:540`); entropy `🪪️identity/🦀️.rs:23` | any persisted installation id |
| 2 join | fold is a pure function of event set + head, ordered `(hlc, id)` (same file); clocks merge on ingest (`⚙️engine/🧳️bundle/🦀️.rs:716`); dedup by mutation id (`admit_remote_envelopes`); lossless `encode_envelopes` | per-author or multi-writer storage (none found; db WAL is single-writer) |
| 3 waiting | causal DAG `Pending/Waiting`; G's gesture members release only when complete; `BlobFolder` is content-addressed, multi-writer safe and says `Pending` for a blob still replicating (`🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs`) | file-level states, gap detection |
| 4 laws | two-replica tests and one folder external-edit test | two/three writers over an unreliable drive |

## 3. Identity

`author = installation + OS user`: 128 random bits, never derived from document or folder, plus a display name (default "Installation 1a2b"). It goes into the actor string, the segment directory and the ledger of own files. The **HLC actor word must then be random per process** (`replica_hlc_seed`), or two windows tie; the native sync actor derives it from the actor string today (`🎬️actor-construction-drive-and-commands/🦀️.rs:44`; the store's own clock word was not traced).

| Host | Where it lives |
|---|---|
| Native | `identity.json` in a **non-roaming, non-synced** per-user dir: `%LOCALAPPDATA%` (not the `%APPDATA%` that ui-prefs uses), `~/Library/Application Support`, `$XDG_CONFIG_HOME`; override by env for tests/devcontainer |
| Web | IndexedDB of the origin, created under `navigator.locks` (all tabs share it) |
| wasm guest | never stores it; the host passes it at instance open. No `local` fallback; `LOCAL_ACTOR_ID` stays for genesis and tests |

| Event | Result |
|---|---|
| Two windows | same author (one person, one undo history, survives reload); each writes its own segment files. **Decision to confirm:** Ctrl+Z in window A may take window B's latest edit. |
| Profile copied / disk cloned | stored id carries a hash of the OS machine id; mismatch → new id. A segment under our id that carries another machine hash, or one that appears while running and that no window of ours wrote → state "another copy writes as you" + new id (a VM clone is only caught by the second test). No data lost either way (names are content hashes). |
| Reinstall | config dir usually survives; wiped or cleared site data → new author; old edits stay, attributed to the old name, not undoable by you. |
| Signed in to a hub later | hub actor stays hub-issued; out of scope. |

## 4. File layout

| Criterion | A: append-only file per author | **B: immutable segments per author, content-named** | C: one archive, merge on conflict |
|---|---|---|---|
| Conflict copies | only if one author has two writers; reader must parse both and dedupe | harmless: files are identified by content, the name is ignored | the normal case; must find and parse every vendor's naming; loses if a copy is missed |
| Partial / torn | prefix parsing, per-record checksum; never truncate others | hash ≠ content → not yet a file | whole document unreadable |
| Rename atomicity | not used; appends over SMB can tear | stage + rename; if the drive breaks it, the hash still protects | required, and not enough |
| File count / sync traffic | lowest count; whole file may re-upload | grows per save burst, bounded by self-compaction; uploads only new bytes | one; full upload every save |
| Size | event deltas | event deltas | full archive × records (today) |
| Open | read N files | read more files; online-only placeholders need downloading | one |
| Two windows, one author | needs a lock or a file per process (= B in effect) | free | clash |
| Compaction without coordinator | rewriting own file races the other window | merge own segments into a new one | impossible safely |

**Recommend B.**

```
Budget.semio-doc/                 one document = one visible directory
  genesis-<hash>.pack             immutable; two different ones → blocked, never silently chosen
  a/<author>/<hash>.seg           header: version, document, author, name, writer nonce, machine hash,
                                  previous segment of this writer, superseded hashes; body: encode_envelopes
  blobs/<aa>/<hash>               existing BlobFolder
```
- **Write:** one segment per released batch (a gesture is never split). Never modify, never touch another author's directory. Local durable copy first, so a folder that refuses is retried, never diverged.
- **Read:** union of all verified segments → dedup by mutation id → DAG → fold. **A disappearing file never removes history.** Same mutation id with different payload → file marked damaged.
- **Gaps:** a segment naming a missing predecessor (or an unmet dependency) → it and its dependants wait; other authors keep flowing.
- **Compaction:** only by the author, over its own segments, above a threshold (e.g. 64 files); the merged segment lists what it supersedes; the old files are deleted only in a later session, so late deletion/early deletion cannot create a gap. No rewriting of others, no history truncation (that would need a coordinator).
- **Checkpoints:** stay history transitions (events). Materialised-state caches live in the local data dir, never in the folder.
- **One document:** copy or move the directory. Mail: **Export** → the existing single document archive; Import reads it. Finder/Explorer show a folder, not an icon-file (packaging it needs app registration: not planned).
- **.xlsx and other ordinary formats:** an explicit export (stage + rename), never an authority and never re-read automatically. Two exporters → the drive may keep a conflict copy of a derived file, which is harmless.
- **Media:** `secure` blobs before the segment that names them (already done for the log).
- **Path length:** about 60 chars below the document directory plus the staging suffix; admit at create time against the 256 limit (`natural-file-path-boundary.md`).

## 5. Visible states (every one en + de; document stays usable unless stated)

| State | Trigger | en / de | Editing |
|---|---|---|---|
| Waiting | gap, unmet dependency, missing blob, placeholder | "Waiting for files of X (3)" / „Warten auf Dateien von X (3)“ | yes; those changes not shown, none half applied |
| Downloading | first open, online-only files | "Downloading 12 of 40" / „Lade 12 von 40“; cancellable | after genesis |
| Damaged | hash mismatch unchanged for a settle time | "A file of X is damaged: …" / „Eine Datei von X ist beschädigt: …“ | yes; retried on change |
| Copy found | a second file with equal content, or a renamed one | info only: "The sync service made copies; nothing is lost" / „Der Synchronisationsdienst hat Kopien erstellt; nichts ging verloren“ | yes |
| Same author elsewhere | section 3 | "Another copy writes as you; this one got a new name" / „Eine andere Kopie schreibt unter Ihrem Namen; diese hat einen neuen erhalten“ | yes |
| Two originals | two different genesis files | "Two different originals: choose one to open" / „Zwei verschiedene Originale: eines auswählen“ | **no** |
| Not saved | folder refuses or vanished | existing `folder-write-failed` | yes, kept locally and retried |

## 6. Build plan (after G lands; each step green on its own; no compatibility path)

| # | Step | Files |
|---|---|---|
| 0 | Model + law fixtures first: Python drive simulator (delay, reorder, duplicate, rename to vendor conflict names, truncate, delete, online-only) with 2 and 3 writers; it computes union and order itself | new `🏪️store/📂️shared-folder/{🧬️schema,🧪️tests,🧫️fixtures}` |
| 1 | Identity, injected everywhere; remove `local` fallbacks; random HLC word. Fixes undo even on the old layout | new `🪪️identity/🏠️installation` (rs, ts); the five sites in §1; construction `:44`; React `identity-and-directory-state`, `channel-adapter`; wgpu `shell_actor`; MCP `actor_label` |
| 2 | Segment codec + pure union/gap/dedup reader, rs and ts twins, against step 0 | new `🏪️store/📂️shared-folder` |
| 3 | Native endpoint: write/compact own segments, scan `a/*/` + blobs, progress and cancel; states | `ACT`, `🔌️actor-socket-types-…folder-endpoint`, `🎬️actor-construction-drive-and-commands`, actor `🦀️.rs`; delete `FolderEventLogStorage`, `🧹️compaction.rs`, `📖️archive-source.rs`, `📖️archive-readback.rs`, the Pack endpoint |
| 4 | Hosts that read the old log | `🌉️mcp/🏠️workspace/*`, `🏃️run/🏃️space-runner`, wgpu `📂️doc-open`, `📦️blob-batch.rs` |
| 5 | Web + dev route: the worker sends **envelopes**, not whole archives | `WEB`, `🧱️backbone-vite-plugin`, `🗄️backbone-storage` (delete `📜️event-log`), `🏛️ShellHost/🗂️local-catalog` |
| 6 | States in both renderers, en + de; export/import of one document | `💾️saved-state`, wgpu shell vocabulary, sync status event |

Full list of users of the old classes: `/private/tmp/claude-501/s/286827391053/scratchpad/search/d25eb65dc957f88d.txt` (includes cad and puzzle tests).

**Overlap with G:** `🔄️sync/🦀️.rs`, `🧵️backbone-worker-wire-and-history-envelopes`, native actor folder, endpoint, construction, hub-frames and mod files, wasm actor, `📡️spr`, `📡️replication/🔗️causal`, worker hub files. G's `held_members` and `history_edit_from_gesture` in `ACT` become unnecessary for folders (segments carry envelopes whole). So: **G lands alone and first.** Landing this first would force G to be rebased.

**Laws** (each with 2 and 3 writers, checked against the simulator): (1) same final state on every replica for every delivery order; (2) every acknowledged operation is in every converged replica; (3) no writer ever modifies or deletes another's file; (4) a truncated, renamed or duplicated file never changes state except by adding whole gestures; (5) a gesture is all or nothing; (6) undo takes only own edits, also after reload; (7) compaction at any moment, with deletions delivered before additions, loses nothing; (8) two installations never share an author; a copied profile gets a new one.

## Doubts (not verified)

1. **Composed documents.** Member operations are not relayed per operation today (`BackboneMessage::Member` is refused by the actor; members travel inside whole archives). Segments need a member address and genesis per member, and the store must hand over member events. Probably the largest piece; check which plugins (XLSX included) use owned members before step 2.
2. Every path where the store hands the actor a whole archive (`persist_archive`: checkpoints, imports, rebootstrap) must become events or a new genesis. Not enumerated.
3. That an operation arriving late with an older timestamp gives the same **live** state as a fresh replay: the fold is pure by its contract, the incremental path was not traced. Law 1 must compare both.
4. Uniqueness of edit/operation ids across installations (minted through `EntityIdentityAuthority`; source not traced).
5. Drive behaviour (conflict names, delta upload, iCloud eviction, SMB rename) is from general knowledge, not tested. On systems with `.icloud` stubs an evicted log reads as absent and today a new genesis would be written over it (`ACT:163, 264`); the new reader must treat unknown/stub entries as "waiting".
6. Concurrent writes to one cell resolve by `(hlc, id)`; a skewed clock wins until others have seen it. Keeping `observed`/`target` makes such overlaps visible, but the notice itself is hub-graded today and needs a local twin.
7. Open time with long histories: no shared snapshot exists in B; a local cache helps only after the first open.
