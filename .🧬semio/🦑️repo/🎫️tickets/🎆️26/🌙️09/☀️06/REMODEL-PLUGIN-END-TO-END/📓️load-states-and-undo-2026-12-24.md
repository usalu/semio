# Loading, finalizing, Dismiss and undo of a load (24 Dec, read from code; nothing was run)

## `reopen-hydrate` in live
Landed three-way at 21:28 without conflicts (backups `~/.rb/work/reopen-hydrate/live-backup`): batched receiving, hydration caller, large-document law, dsl law and fixture. Compiled and tested in `rm` only; the live tree was not compiled, the dsl law `a_batched_turn_receives_a_long_text_as_the_single_steps_do` was never compiled anywhere.

## Undo of a load: what live has, `rm` lacks (not ported)
Live records a whole-document load as a history transition `Load` that holds the replaced document (deflated, whole pack and history) inside the loaded one's history; undo restores it and records the way back (at most one record per direction, so loads nest; 16 MiB archive limit, refusal `document.load.history-too-large` / `-suspended`).

- New: `replication/causal/transition/📥️load` (89 lines), `store/io/text/📥️kept-document` (124), a law there, `replication/🧪️history-load` (TS).
- Changed: transition, fold and wire of replication (Rust +170, TS +69); `spr` exports; store text replay (+82); plugin `instance-root` of children (+116, `keep_load_effect`) and of stores; reserved history routes (+27, undo/redo across the load); history dispatch (`can_undo`); projection schema rows; shell TypeScript (`shell.documentRestored`, a `LoadDocument` effect carrying a whole archive, host mode, time travel, example switching). About 10 production Rust files in 4 crates and 4 TypeScript files.
- Overlaps the files of `reopen-speed` (export path, instance root) and changes the persisted history format, so component and browser shell must move together.
- Live itself looks unfinished: `plugin-runtime-plugin-builder-contract-part-6/🦀️.rs` includes `📥️document-load-undo/🦀️.rs`, which does not exist in live.
- Verdict: large and risky for the second build; not staged. The picker law stays red for this reason.

**File > Import Document is not affected either way.** It creates a new program instance, loads the archive into it and then shows it (`importDocumentArchiveOnce`, built shell and live). The open document is not replaced: uncommitted edits are first committed as a checkpoint `auto`, the old document is persisted and retired. There is no load to undo; live keeps only loads that a guest verb emits (`Effect::LoadDocument`, e.g. switching an example).

## What a person sees (built shell `~/.rb/pg`, English / German)

### File > Import Document and Open
| Moment | Text | Kind |
|---|---|---|
| running | a task in Tasks named after the file, with progress; Cancel | state |
| done | `Opened “{file}” as a new document.` / `„{file}“ als neues Dokument geöffnet.` | success |
| not an archive | `“{file}” is not a document archive.` | test input or export fault |
| refused by the program | `“{file}” could not be opened as a document.` with Retry; the console has `[os-shell]` plus the cause | **failure of the product** |
| cancelled | `Import of “{file}” cancelled.` | expected after Cancel |
| second import meanwhile | `Another file is still being opened — wait for it or cancel it in Tasks.` | test too fast |
| no document window focused | `Focus a document window first — …` | **test mistake** |
| over the size limit | `“{file}” exceeds the {limit} limit for this import.` | limit |
| load of an open folder/kept document | `“{file}” could not be loaded; the previous document is unchanged.` / `Loading “{file}” was cancelled; …` | failure / cancel |

Cause codes in the console: `plugin.document-load.` `incomplete` (bytes lost on the way: product), `history-invalid` (history unreadable: product), `member-invalid`, `member-too-large`, `members-differ`, `too-many-members`, `too-large` (limits), `busy` / `changed` (something else ran meanwhile: often the test), `unavailable`, `operation-unknown`, `other-document`, `failed`.

A large document is slow, not stuck: in the unoptimised native test 3.4 MB of history load in 24 s, almost all in hydration.

### Tool run (reconstruction)
| State | Status text | Buttons |
|---|---|---|
| starting, running, paused | `Starting`, `Running`, `Paused` | Pause/Resume, Step, Abort, Finalize (`Available once the run has started`) |
| complete | `Complete, ready to finalize` | Pause/Resume, Step, Abort, Finalize (every non-terminal state shows these four) |
| finalizing | `Finalizing`, then `Saving … {pct} %` | the same four |
| finalized | `Finalized`; attempts and steps stay; the preview is cleared (new with `run-trace`) | Start, Dismiss |
| aborting / aborted | `Aborting` / `Aborted, nothing was changed`; no counters, steps or attempts; the preview stays | Start, Dismiss |
| faulted | `Failed, nothing was changed`; the reason is a step; the preview stays | Start, Dismiss |

German buttons: Starten, Pausieren, Fortsetzen, Einzelschritt, Abbrechen (Abort), Abschließen (Finalize), Schließen (Dismiss). Panel headings: `Steps` / `Schritte`, `Attempts` / `Versuche` (only with records, never when aborted). Refusals: `toolRun.stale` (button of an old generation: test clicked late), `toolRun.busy`, `toolRun.illegal`.

- Dismiss removes the run and its report and clears the preview. In the native law it took 6 turns.
- A red after Finalize: preview still drawn over the mesh = `run-trace`; no mesh although `Finalized` = product; panel gone without Dismiss = product.

### Undo after a load (second build, without the port)
- After switching an example: history has no edits and Undo is disabled. That is today's behaviour in `rm`, not a test mistake; the picker law expects live's behaviour.
- After Import: the imported document brings its own history; Undo steps through its edits (a finalize is one step) and never returns to the previously open document.
