# A document with an imported image does not reopen (read on l2n and p6, nothing built)

| Patch (`git apply -p1` on l2n) | What |
|---|---|
| `folder-never-overwritten-on-l2n.patch` | point 4, web only |
| `reopen-after-image-import-on-l2n.patch` | points 1 to 3, Rust, not compiled |

## 1 Why the load is refused in RetireHistory

Read for certain:
- The standstill watch compares `progress_mark()` (`💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs:543`): phase, record, operation, edit, semantic, message, pin, fold, replay. In `RetireHistory` (also `RetirePack` and the two envelope closes) **none of these moves**, however much is closed. So 30 s of closing is refused even when it progresses. An imported image puts about 1.4 MB into the history that is closed there.
- The watch only runs on turns that posted something or spent work units (`🪜️maintenance-ladder/🦀️.rs:438`). A step that can never be funded posts nothing and would normally not reach it.

So the likelier reading is: it progresses, slowly, and is not counted. **Not proven**: your other idea, one indivisible backing larger than the turn's release stock (the 3900×3000 crash shows such a demand: 1 572 864 against 441 858 left of the turn), is not excluded; I did not find the browser's grant for this path. Why closing 1.4 MB takes over 30 s I did not find either (one item per hydration step is part of it, `drive_hydration_retirement`).

Fix in the patch: a turn of closing that posts something counts (`retired_turns`, tenth value of the mark, also shown in the stall text). A close that posts nothing still faults. If the load then still fails, the text will show `retired_turns` standing still, and it is the grant.
Against the notes: `paged-receive-progress` is the same fault one phase earlier (progress not counted); `exhausted-item-grant` and the caller-loan patches concern forced grants and do not touch this.

## 2 "holds document X, not X"

`🧯️close-host-drop-and-pair-merge/🦀️.rs:168` refuses on document id, schema **or** first-snapshot digest, and names only the ids. With equal ids it is the schema or, far more likely, the first snapshot: after the failed load the program still holds its own document of that id, begun from another snapshot. The patch names the differing part. Why the second attempt merges instead of loading I did not trace.

## 3 Native law

`a_document_with_an_imported_image_reopens_under_browser_grants` in `🔁️paged-reopen`: import through the file command (256², 512², 1000², 3900×3000), archive, reopen under Raster's maintenance grant with the release stock capped at 1 526 592 (the figure from the version 1 crash; the real value on this path is unverified, it is a fixture row). The existing paged-reopen law passes although the site fails, because it puts its image into the first snapshot and saves an empty history.
If the new law passes without the fix, the native clock (standing still in these laws) hides the 30 s: then assert on `retired_turns` or run it with a moving clock.

## 4 Overwriting the stored document

It could happen, in two ways:
- `published()` wrote the folder at once, also **while the first read-back was still loading** (30 s) and for any batch the program published then (`🗄️shell-uri-documents/🔸️open-document/🟦️.ts:52`, `⚡️host-effects/📥️document-load-effects/🟦️.ts:127`).
- A later read-back that failed left the document attached and written, over content it never took.

Fix: the writer is held from attach until an archive is taken (or the folder is found empty), and held again when a later read-back fails; a write asked for meanwhile happens once an archive is taken. A failed first load never writes. A load the person cancels keeps the designed behaviour (stays written).
Ran with Node: the folder read-back laws 8 of 8 (three new) and the persistence corpus 3 of 3. Not run: type check, bun, browser.

Not checked: whether the stored file of the failed run was already overwritten ("reconnect ... ends without the image"). Compare its size with 2 050 093 bytes before using that origin again.
