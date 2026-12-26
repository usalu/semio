# Second tab: cause and the fix taken for the static site (2026-12-24)

## Cause (read in `l2n`, `🏪️store/👷️worker/📁️folder/`)
Every tab keeps its own copy of the document's stored archive (`state.folderArchive`) and writes whole archives.
- `✍️write/🟦️.ts` `drainArchiveWrites` → `folderDivergedFromHeld`: a sibling's write makes the stored bytes differ → write refused, `external-divergence`.
- `🟦️.ts` `pollFolderOnce`: `!echo && facetBacklog.length === 0 && folderWorkUnacknowledged(state)` → `external-divergence` as well, and the sibling's archive is **not** taken.

So a tab with one unsaved edit and a newer stored archive can neither write nor read; `resumeBlockedFolderArchive` runs only after a read that is no longer refused. Nothing ever clears it (a reload does, dropping that edit).

A real fix merges the sibling's archive into the tab (`documentArchiveReplaced` already merges) and then **re-encodes** before writing; writing the queued bytes would delete the sibling's edits. That spans the store worker and the shell: too large for version 2. It also affects the served shell, not only the site.

## Taken for version 2: one editing tab (static site only)
`site/boot.js`: a Web Lock `semio-editor` held for the life of the page. A second tab loads nothing, shows the notice (EN, DE, or both) and starts by itself when the first tab is gone, reading the latest stored document. Not "read-only": it does not open the editor at all.

Tried on 6180: second tab showed the notice; after closing the first it started the editor, no console error. Not tried: two tabs opened in the same instant, Safari, Firefox.

The next `site/pack.ts` run includes it; no app or component change.

## Accepted for version 1 (coordinator), and the gate as packed
The second tab waits; the real merge goes to l3. **For l3, the cause:** a tab with unsaved edits that finds a sibling's newer archive refuses both to read and to write (`🏪️store/👷️worker/📁️folder/🟦️.ts` `pollFolderOnce`, `✍️write/🟦️.ts` `drainArchiveWrites`/`folderDivergedFromHeld`), and nothing clears it. The fix needs: merge the sibling's archive into the tab, then re-encode before writing.

`site/boot.js`: the tab queues for the lock `semio-editor`; the notice appears only if the wait lasts 1.5 s; without `navigator.locks` the editor starts with a dismissible warning (EN, DE).

Checked on 6180: reloads (also one during startup) never showed the notice; a second tab showed it and started once the first navigated away, and earlier once it was closed; without locks the warning showed. **Not tested:** a crashed, killed or discarded tab (by the Web Locks specification the browser releases a lock when its holder's document is destroyed, however that happens), Safari, Firefox.

`site/routes.js`: database version 2 with a new store `meta`, key `"<uri>\n<documentId>"`, value `{ createdAt, savedAt }` (ms, device clock). All files of a site must come from one pack: an older store script cannot open version 2.

Seen once in the packed check (6182): after a reload a 1 MB document showed only its first layer for about two minutes although the stored bytes were complete; the next reload showed everything.
