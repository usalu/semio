# Browser data-loss review

Static review; no builds or tests were run.

## Unsaved bid comparison is discarded when switching project or request

Compare bids, mark one preferred, and leave the comparison unsaved. Creating or switching projects invokes `switchProject` (`app.ts:988`), which clears `bids` without a confirmation or a save opportunity. Selecting a saved request similarly invokes `clearBids` in `selectIssue` (`app.ts:449`). Returning to the original project does not restore the files or preference. The saved-comparison action already explicitly warns before replacing an unsaved comparison (`app.ts:3031`), but these routes bypass that protection. Guard every route that clears or replaces an unsaved comparison, allowing save, cancel, or explicit discard; cover project and request switching and the clear-view action.

## Reload silently loses a memory-only project

If IndexedDB cannot be opened, `start` sets `saved = false` and continues with in-memory edits (`app.ts:3560`); `Journal.append` returns without persisting when `db` is absent (`store.ts:269`). `beforeunload` protection is registered only during an active write (`app.ts:202`), so once an edit finishes, refresh or closing the tab discards the project without a browser warning. The status says “Memory only”, but does not protect against accidental navigation. Keep an unload guard while a memory-only document contains changes that have not been exported, and test the storage-unavailable path, including after replacement and undo.

## Resolution and verification

The Pages editor now offers to save locally when available, cancel, or discard the current unsaved comparison before switching projects, leaving or changing requests, deleting the active request or clearing the comparison. Cancel keeps the current dialog and form inputs. Saving opens the comparison form and leaves the user on the current project. A subsequent switch uses the saved copy. Removing the final bid or a preferred bid also triggers this protection. The existing recheck against a newer request still explicitly announces the preference reset. See [dialog checks](dialog-comparison-review.md). An unsaved comparison also activates the unload warning.

The [fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/comparison-protection.json) and Chrome workflow passed. They cover keeping the preferred bid on cancellation, saving the comparison before leaving the request and intentionally discarding a comparison during project creation and import. The German flow also checks the prompt during a Swiss mixed-rate comparison. See [memory-only navigation](memory-only.md) for the other finding.
