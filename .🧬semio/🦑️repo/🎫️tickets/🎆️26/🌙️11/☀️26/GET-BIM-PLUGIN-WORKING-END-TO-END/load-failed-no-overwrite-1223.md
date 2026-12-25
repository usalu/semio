# A document whose load failed is never written again (2026-12-23)

Patch: `load-failed-no-overwrite-1223.patch` (`patch -p1 --binary`). Applies to **live without the batch**, and also on top of the batch and of `history-rescue-rest` (dry run, `-F0`, no failed hunk).

**State: found and fixed by reading. Nothing reproduced, compiled, type-checked or run** (memory embargo): no `cargo`, no `tsc`/transpile, no `bun`/`node`. Ran only `rustfmt` parse of each changed Rust file and a JSON parse of the fixture.

## Is it real in LIVE (no patches)? Yes.

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

After a refused load the program keeps what it had before (archive loads are all or nothing for the parent document): the previous, or the empty, content. The question is who may still write it.

### React shell: full overwrite
| Situation | Holds | Attached? |
| --- | --- | --- |
| first read-back after attach fails or is cancelled | previous content | no, detached (already safe) |
| **a later read-back fails or is cancelled** (`FolderReadBackRouteV1#drive`, `E/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`) | the older document | **yes, "stays attached and written"** (its own law said so) |
| **a later merge throws** (handler's outer catch) | the older document | **yes** |

The store worker already holds the newer archive as the folder's content before the shell loads it (`M/🏪️store/👷️worker/📁️folder/🟦️.ts:95-102`), so the next write passes `folderDivergedFromHeld` (`…/✍️write/🟦️.ts:87`, `:169-180`) and replaces it whole.

Writers: autosave (`🔸️open-document/🟦️.ts`, persistence closure), explicit save and close/retirement (`📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `persistAttachedProgramDocument`). Both take their bytes from `readOwnedDocumentArchiveV1`. No other writer of an attached folder document was found; guest crash recovery was not traced.

### wgpu shell: appends, and relays to the hub
| Path | Attached after failure? |
| --- | --- |
| folder open / reconnect (`restore_folder_archive`), hub first open (`seed_hub_document`), natural file open | **no**: the channel is attached only after a successful load (`…/🚰️frame-pumps/🧭️pumps/🦀️.rs`, `FolderRestored` arm). The suspicion does not hold for opening. |
| **`DocumentArchiveReplaced`** undecodable or refused, **`RemoteMutations`** refused (`…/🖐️pointer/🎬️shell-actions/🦀️.rs:119-160`) | **yes** |
| **rebootstrap reseed** load refused (`…/🚶️session/📨️command-dispatch/🦀️.rs`) | **yes**, and retried |
| `DocumentBackbone` refused | detached, but after routing the guest's retirement effects to the writer |

While attached, every further edit is appended to the archive that never loaded (`persist_operations`, `M/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:204`) and sent to the hub. The wgpu shell never sends a whole archive, so it corrupts by appending, it does not replace.

## The fix
One gate per shell (two languages, so not one place for both).
- **React:** `FolderArchivePersistenceV1.writable`, required by type in `ArchiveOwnerEntryV1`: `readOwnedDocumentArchiveV1`, the only source of bytes for every writer, answers nothing while it is false. `FolderReadBackRouteV1` suspends before every merge or load, resumes only when the program took the archive completely, and detaches on **any** failure, first or later. A write asked for during a successful load is made afterwards.
- **wgpu:** `SyncState::release_unloaded_document` stops the actor first, then retires the guest binding and drops its effects. All four failing paths go through it.

Behaviour change: a failed later read-back now detaches the folder (it stays remembered) instead of staying attached. Outcome `cancelled` is gone.

## Laws (written, not run)
| Law | Covers |
| --- | --- |
| `🧪️folder-read-back` + corpus | failed/cancelled first load, unmergeable first archive, failed merge, failed/cancelled later load: then autosave, merge-write, ingest and absent leave the stored bytes identical; a write during a good load is made afterwards |
| `🔏️folder-archive-owner` | no bytes while not writable (explicit save, close) |
| `actor-tests … a_detached_document_writer_leaves_the_folder_bytes_identical` | native actor: after detach, autosave, whole-archive save and external poke leave the bytes identical |
| `🚫️wgpu-unloaded-document` | the wgpu shell keeps no writer |

Not covered: the four wgpu arms are not driven one by one (needs a guest that refuses a load). Existing test fakes got `persistence: { writable: true }`.

## Still open (needs a wire change)
The persistence layer adopts a new archive **before** the shell has loaded it. A write already posted in that instant, or wgpu edits queued before the release, still reach it. The complete fix: the store worker and the native actor refuse writes until the shell acknowledges the delivered archive (new message in both, about 8 files). That would also make this one rule in one place for both shells' transports, and hold if the shell crashes mid-load.

## Review and replacement (2026-12-23)

**`load-failed-no-overwrite-1223.patch` is superseded: do not apply it** (compile error below). Apply `…-react.patch` (TypeScript, first) and `…-wgpu.patch` (Rust). Both use `patch -p1 --binary`. Each dry-runs clean with `-F0` on live alone, and in sequence after `history-id-guard` → `split-durable-group` → `history-copy` → `history-rescue` → `history-rescue-rest`. Nothing was compiled, type-checked or run; every changed `.rs` file parses with `rustfmt`, the JSON parses.

### Faults found and fixed
1. **Explicit save and close still overwrote a kept file after the detach.** With no attached session both go to `keepOrReattachProgramDocument`, which wrote the program's older content to the kept document through `writeLocalDocumentRef`. Fixed: `UnloadedDocumentsV1` records (folder, document); that writer refuses it. A complete load from that folder releases it.
2. **Compile error:** a let chain in the edition-2021 crate `semio-renderer-wgpu-shell-sync`.
3. **A law that could not fail:** "a write asked for while a load runs" asserted inside the load port, whose rejection the route swallows.
4. **Silent unsaved state:** a read-back load superseded by another load left the session attached and unwritable with nothing said. It now raises the notice.
5. **No lasting notice.** React: `UnloadedDocumentsNotice` (`role=alert`, EN/DE, buttons Save a copy / Load again / Hide). wgpu: the folder reconnect band says the document is not saved.
6. **wgpu release left `sync_backbone_uri` set**, so the sync panel still showed the document as attached.
7. **wgpu browser build:** attaching folder B while A was bound, with B loading and then failing to refresh, left A bound and B's content to be flushed into A.
8. The new React law is named in the React engine suite list (an unlisted suite is not run).

### Writers after release
| Writer | State |
| --- | --- |
| autosave, attached explicit save, close | closed: `readOwnedDocumentArchiveV1` |
| detached explicit save, close, agent keep/publish, replayed shell command | closed: `writeLocalDocumentRef` refuses the failed (folder, document) |
| save-as / export | a download, or a copy in another folder; the failed one is untouched |
| sync relay | closed after release (port retired, actor detached). **Open during a later load** in React: `documentBackbone` sends are not suspended (hub documents) |
| crash recovery | released sessions are not rebound; a rebind loads before it attaches |
| another window, same folder | its own shell; the store worker refuses a write over an archive it has not read. **Open:** the adopt-before-load window |
| wgpu native / browser | actor detached / host route never bound to a failed load |

### Unsaved work
Edits made after the release stay in the program only. Save a copy exports them; Load again replaces them. Closing a kept document whose write is refused raises the keep-or-discard question.

### React tests to run
| Test | Without the fix |
| --- | --- |
| `bun test 🧰️framework/🛍️products/💻️os/🧪️tests/🧪️folder-read-back/🟦️.ts` | fails |
| vitest `…/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🧪️tests/🟦️.tsx` | fails (module absent) |
| `…/🧑‍🎨engine/🧪️tests/🔏️folder-archive-owner/🟦️.ts` | the new case fails |
| `💾️natural-scope`, `🧷️shell-wiring`, `🔏️archive-owner/🧪️tests` | fixture updates only, pass either way |

Run also `📬️document-observer`, `💾️document-status`, `💾️saved-state/📏️document-size` (same handler), and `tsc`.
**Not covered by any law:** the handler's mark/release calls and the refusal line in `writeLocalDocumentRef`. `shell-wiring` and `folder-archive-owner` are not named in the React engine suite list.

### wgpu
Only `📺️renderer` wgpu shell crates (`shell-sync`, `shell-prefs`, `shell-view-overlays`, shell, window-actions, tests) and one test-only file under the store sync tests. No library source of a kernel, framework or plugin crate changes; downstream wgpu shell crates rebuild.
**Open:** a released hub or remote document (no remembered folder) gets only the transient refusal and the conflict card, no lasting band. The four failing arms are not driven one by one.

## Law run, suite list, wgpu notice (2026-12-23, later)
- **Run:** `bun test --smol …/🧪️folder-read-back/🟦️.ts` on a private copy. Without the fix 4 pass / 8 fail, with it 12 pass / 0 fail, about 22 MB peak. This replaces "nothing run" for this one law only.
- **Law fault fixed in the react patch:** three refusal rows compared the stored bytes with their state before a *good* first load, whose owed write is legitimate. They are now compared from the refused event on.
- **Suite list:** the react patch now also names `folder-archive-owner` and the shell wiring law (not run).
- **`load-failed-wgpu-notice-1223.patch`** (apply directly after `…-wgpu.patch`): released hub and remote documents get a lasting `role=alert` band with React's EN/DE texts and Save a copy / Load again / Hide notice. It replaces the "Open" item above. Not compiled or run; parsed with `rustfmt`. Save a copy shows only while the session holds that document, Load again only while its program is current.
- All three patches dry-run and apply with `-F0`, no offset, alone and after the history stack.

## Applied to live 2026-12-24 (~06:35)
`load-failed-no-overwrite-1224-react.patch` (rebased; live had gained a save pause in `FolderArchivePersistenceV1`, merged by hand: the writable check runs after the pause). Older `-1223-react.patch` renamed `.held`.
Run in live: folder read-back 12/0, folder persistence 5/0, `unloaded-document` 7/7, `folder-archive-owner` 8/8 (test identities needed `app_instance_id`, as the owner now checks it).
Fail the same with and without the fix: `natural-scope` 2 of 47, `document-observer` 4 of 13. `shell-wiring` 1 of 8 fails because live `ShellHost/🟦️.tsx` no longer mounts `LocalDocumentsDialogV1` (nor `GuestRecoveryNotice`). `tsc` not run.
