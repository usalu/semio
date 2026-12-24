# Package H: file-taking actions and IFC through natural source

Edited only in `C`. Nothing was compiled or run. Names, signatures and visibility were checked by reading; borrow and `Send` inference were not.

`R`, `S` as in `brief.md`. `PB` = `R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu`. `DO` = `S/📂️doc-open/🎨️theme-file-import-and-accessibility`.

## A premise that did not hold

BIM's IFC import is not an action. The only BIM action declaring `fileAccept`/`fileMediaType`/`fileMaximumBytes` is `importIssues` (BCF). IFC comes in through **Open File** on the BIM editor (natural codec `s.stdio.ifc@4`), which natively read the whole file (8 MiB) because only PDF used natural sources. Both routes are done:

- `importIssues` (and any declared action) goes into the existing document.
- IFC (and any binary natural file) above the buffered limit is paged into a fresh instance by Open File, as React does (`📤️document-transfer-tabs`: paged only above the limit; unsupported guest = "file-too-large", nothing opened). Smaller files and PDF behave as before. It does not import into the existing document.

## What changed

| File | Change |
|---|---|
| `PB/🎞️original-media/📂️natural-file-action.rs` (new) | decision (`declared_natural_file`, `natural_file_action`, `admit_natural_file`), driver `send_natural_files` (one file after another, stat before open, streamed 4 KiB pages, rewrite detection, cancel, outcome kinds) |
| `PB/🎞️original-media/📂️natural-source.rs` | a refused `prepare` is now `natural-source.unsupported` |
| `PB/🦀️.rs` | mounts and exports the new module; `native_natural_source` renamed `natural_source` |
| `PB/🌉️program-bridge-entry` | `send_natural_files`; `import_native_pdf_source` generalised to `import_native_source` |
| `PB/🧳️wasm-program-exchange` | `exchange_natural_file` (blobs and ephemeral settled like a command turn); `💾️save/🧮️declaration.rs`: `natural_source()` |
| `DO/🎞️natural-file-task.rs` (new) | picker, lane, progress and Cancel in the Task Manager, `natural_file_sentence` |
| `DO/🦀️.rs` | sentences `import-read-only`, `import-interrupted` (EN/DE); task rows; re-exports |
| `DO/📂️open.rs` | paged Open for files above the buffered limit |
| `S/📂️doc-open/🧬️component`, `S/🐙️state/🧩️session-and-topology` | two `OpeningState` fields and their init |
| `S/🪝️window-actions/⚙️settings-and-dock-persistence` (+ new `🎞️natural-file.rs`) | routing after original media; view-only; effects applied, history re-read, full refresh |
| `S/🖐️pointer/🎬️shell-actions` | polls the tasks each frame |
| `S/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus` | a dropped file whose port action declares a file goes the same way (3 lines in peer g1-m21's area); running tasks keep the pump going |
| `S/🔀️actions/🎬️shell-actions/🎯️dispatch-action` | Cancel reaches the tasks |

No integration request. The menu bar, `🎮️interaction-state` and `Cargo.lock` are untouched.

## Requirement 5: the likely gap was real

The existing natural-source and original-media paths keep only `command_ingress` of a turn (original media also effects); `outcome.effects` of the natural route were dropped. A live document's mutations leave as `Effect::SendMessage { Backbone }`, so an import would not have reached the shared or folder document. Now every turn's effects go to `queue_owned_host_effects` under the owning (plugin, instance), blob requests are answered, and no exchange is dropped on cancel (flag checked between turns). After each settled file the history projection is re-read and a full refresh is owed. The host applies no mutation itself, so undo holds what the guest committed (one batch, by the guest code and notes). Not proven end to end: no test drives a real guest.

## Review 2 (findings 1, 2, 3, 4, 5, 10): all verified in the code and fixed

1. Receipt swallowed by a foreign turn. New `PB/🎞️original-media/📂️natural-receipts.rs`: `apply_turn_result` (kernel pool, the place every decoded turn passes) parks each `NaturalSourceAck` (at most 16, one per owner, sequence, phase). The transfer claims it before it crosses again (owner, sequence, phase, page not yet taken; the loan is checked by `check_ack`), drops the copy of a receipt it got on its own turn, and forgets the instance at the end; `destroy_app_step` forgets too. No lane is held. Mounted by `📡️kernel-protocol/🦀️.rs` and the media-transfer crate. Residual: a turn of another actor granted inside this instance's request is discarded undecoded by `run_turn_once` (effects too, as before this package).
   Original media (`exchange_original_media`, `OriginalMediaAck`) is **not** covered: other receipt type and consumer, so not free. From the shared structure I expect the same hole; not verified.
2. `LoadDocument` / `LoadOperationDocument` whose owner is not the focused instance are refused in the effect arm with `document.load-owner-not-focused` (covers file turns and publications).
3. Alive = primary session, spawned session, every `spawned_apps` entry of the session's panel state, Home projection. Every close and switch path destroys the instance and drops it from these. A task is cancelled only when its instance leaves them. Effects apply mounted or not; `DispatchAction` and `RequestFileOpen`, which the shell cannot run for an unmounted instance ("action owner is no longer mounted"), are held until it is in front.
4. Invocation effects (actions and commands) queue file requests under the asking session (`queue_session_host_effects`); a drop uses the active window's session.
5. The token is selected against the lane and the dialog. The OS dialog itself cannot be closed by the host; its answer is ignored. A dialog has no Task Manager row, so only closing the document or app ends it.
10. Every ended file refreshes, silent ones too.

Added tests (`natural-source`): terminal and page receipts carried by a foreign turn end with success without crossing the guest again; a parked receipt answers only its owner and phase. No test for findings 2 to 5 and 10.

Further edits: `📡️kernel-protocol/🦀️.rs`, two kernel-pool files, `dispatch-action`, `dispatch-app-switch`.

## Endings

| Case | Told |
|---|---|
| above declared maximum (never opened) | `import-size-limit` |
| wrong extension, empty, unreadable, rewritten, prepare or page refused, no natural path | `action-file-failed` (no chunked fallback for a declared action, as React) |
| guest refusal with notice | "“file” was not imported." + notice |
| view-only (Viewer surface, or hub lease without write) | `import-read-only`, before open |
| kernel lost the instance | `import-interrupted` |
| cancel | `import-cancelled`; later files of the list are not sent |
| success | the guest's notice |

## 50 MB in 4 KiB pages

50 MiB = 52,428,800 B. No measurement of a natural-source page turn exists in the repo. Nearest numbers in `T`'s sibling tickets: 53 µs mean native guest turn (`09/23/END-TO-END-OS-HUB-COLLABORATION-MCP/📓️wp-p6.md`, debug, load 37, other work), about 1 ms host round trip per turn (browser, `12/05/…/📓️slow-eval-cadence-1214.md`), 8 ms turn ceiling. Time = turns × cost per turn (`t = N·c`).

| Carriage | Pages | Turns | c = 53 µs | c = 1 ms | c = 8 ms |
|---|---|---|---|---|---|
| 4 KiB, one per turn (today) | 12,800 | 12,804 | 0.7 s | 12.8 s | 102 s |
| 64 KiB, one per turn | 800 | 804 | 43 ms | 0.8 s | 6.4 s |
| 64 KiB, 16 per turn, all taken | 800 | 54 | 3 ms | 54 ms | 0.4 s |
| 16 window, guest takes 4 per turn (estimate in `ifc-large-files-1222.md`) | 800 | about 204 | 11 ms | 0.2 s | 1.6 s |

A `pending` receipt doubles the page turns. Limit: one command page per turn (`Event::CommandIngressPage` holds 4,096 bytes; report F lists what the window needs). With the window, the guest's copy grant per turn and then the decoder limit it. Decode and commit time come on top.

## wasm

Unchanged and not equivalent. The browser door reads the whole file and the wgpu plugin bridge has no natural-source call, so a declared action still receives the chunked envelope there (the guest is expected to refuse it) and Open File keeps its existing limit. Nothing is streamed on wasm.

## Tests

| Package (mount) | Tests |
|---|---|
| `semio-renderer-wgpu-media-transfer`, test `natural-source` | decision against the React fixture rows `actions` (`📚️natural-source/🧫️fixtures/🔣️.json`); admission; fake guest: existing instance and declaration, success notice, refusal then next file, unsupported, cancel in the middle, rewritten file, oversize and view-only never opened (unreadable permissions on unix) |
| `semio-renderer-wgpu-shell-tests-chrome-3` (`ST/📎️natural-file-action`, one `include!` in `ST/🦀️.rs`) | every failure sentence EN and DE against the React source; notices; declaration found on an app |

The sentences are checked against the TypeScript source text; React has no shared JSON table for them.

## Unsure, not done

- Compile: `Send` of `ProgramBridgeEntry::send_natural_files` and its closures; lifetimes in the generic driver.
- `natural_file_interrupted` matches kernel error texts by substring. A broken hub link alone does not interrupt (the local guest keeps working and commits wait), so that sentence only appears when the instance is lost.
- No shell-level test drives routing, effect application, the Open File size switch or view-only detection.
- Progress is shown in bytes (`done/total`), for Open File in percent as before.
- A guest notice for IFC's import summary depends on the guest sending one; per `ifc-large-files-1222.md` BIM reports omissions as the issue `ifc-import-report`.
