# 📎️ "Attach race" on the published static site (2026-12-24)

Trace: `attach-race-1224/probe.ts` (queue job `16-attach-probe`) against `site-2/pages`; timeline in `/Users/ueli/.l/3f08/xlsx-work/attach-probe/timeline.log` (every worker message with its time). Reproduced at the first try.

## The premise does not hold

The first edit attaches nothing. Opening a file keeps it at once: the folder writes to `/@browser/os/local-documents/<hash>` happen at open time, before the first keystroke, and every edit is written there. No gesture was lost or reordered: the document took A3, then B2, then the undo, and the saved file has B2 = 3.

## Causes

| Symptom | Proven cause |
| --- | --- |
| Undo "never happened" | The undo ran (job `undo` 110 ms after the commit of B2). The screen kept showing 5: a written grid entry stays over its cell until a newer UI publication. None came between the commit of B2 and the undo, so the publication after the undo equals the one before the edit and the cell never changed. The entry stayed until a save re-rendered the grid. |
| Bar "Not saved yet" | `ShellHost` took only a document bound to the program's autosave folder for the bar. An opened file is bound to `os/local-documents`, so the bar said "fresh" for a saved document. The documents list of the band still lists the autosave folder only (open). |
| Save File takes 42 s | No shell timer, lock or retry. After the undo the guest (`stdio-office`) keeps answering `more-work` with nothing to publish (1305 turns in 90 s, 10 units each, after a `LocalInteractionQuery` and four `surface-visible` events), ended only by the shell's zero-progress bound `PLUGIN_UI_QUIESCENT_CONTINUATIONS`. During the save single turns take 4.4 s (about 1024 drive steps of 4 ms each); each command of the save waits for the running turn, and seven to eight of them add up to the 42 s. **Not fixed.** |

## Fixes (in `xlsx-rebased`)

- `📬️entries`: `GridEntriesV1.supersede()`; a command ordered after the entries (not save, export, print) forgets the written ones. Also in `features-large`.
- `🗃️browser-documents`: `browserAttachmentV1`, the attachment anywhere under the browser data folder; `ShellHost` uses it for the bar and the writer watch. The recovery keeper still sees only the autosave folder. Rebased only (these files are not in the stage).
- `ShellHost`: the rebase merge had dropped the import of `browserShownStateV1` (live has it); restored.

## Laws

- `📬️entries/superseded.test.ts` + `🧫️superseded.json`: 15 pass (8 failed before the fix), SQLite replay of the table.
- `entries.test.ts` 30, `commands.test.ts` 13, `browser-documents` 9, `typed-entries-retirement` 9: all pass, each file on its own. In one bun process `commands.test.ts` has 2 failures, the same before and after the fix (module state shared between test files).
- Vitest (interpreter suite, draft registry, autosave hooks): **not run**, no capacity grant within 30 minutes; queued as `queue/17-attach-laws.sh`, result in `logs/17-attach-vitest.txt`.
- No law reproduces the guest's endless `more-work`; it needs the component. No type check of the edit ran.

## Next browser proof must show

1. Type A3, type B2, undo at once: B2 reads 3 within a few seconds, redo reads 5.
2. The bar reads "Saved in this browser." after opening a file, never "Not saved yet".
3. Save File under 2 s. Expected to still fail until the guest's `more-work` loop is found: rerun the probe and compare the turn count after the undo.

## Open: the guest loop

Find in the framework's Rust reactor what still reports `more-work` after `LocalInteractionQuery` plus `surface-visible` when nothing is owed (all patches were acknowledged), and why one turn then runs about 1024 original-drive steps although `wallMs` is 100.
