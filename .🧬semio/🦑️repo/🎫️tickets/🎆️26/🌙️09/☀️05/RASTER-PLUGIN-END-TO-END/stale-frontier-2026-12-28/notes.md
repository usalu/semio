# Input overtaken by a publication killed the guest (28 December)

Cause: an input's lease is issued in one turn and its operation mounted in a later one; a publication in between failed an `InvariantViolated` check, which ends the guest.
Fix: the mount no longer compares frontiers. The operation carries the generation its lease was issued on, so publication alone decides (rebase, publish, or `interactive-job.stale`, which the host runs again). Tool and utility selection always publish.

Also no longer fatal: window config / transient capture overtaken, export preparation overtaken (now a refusal, not prepared again), configuration command decoded while the document moved.

Law: `an_input_overtaken_by_an_import_at_every_turn_is_taken` (raster import-rebase), fixture `dispatch_fixture_action_overtaken`. Not compiled or run when written; it counts only if it also fails without the fix.

## Other overtaking checks

- Handled already: presence/transient publications (`withdraw_overtaken`).
- No caller: `📤️archive-export-owner.rs` generation check.
- Not verified: tool-run overlay fold/source "unchanged Store frontier"; history-preview checkpoint read; composed-member group "stale before visibility"; paged child query "stale or foreign"; picker read "revision changed" (also fires on cancel).
- Not covered by any check: a store change between an emission being produced and its lease being issued.

## Follow-up (same day)

**Host rerun** (`🚀️program-dispatch`, `rerun.py`): at most 8 reruns. After the last one the person is told in English or German; before, nothing was shown. The commit hold now stays over all reruns of an input (before, a later input overtook the one being rerun). A publication that already landed in one lane reports `interactive-job.partially-applied`, which is not rerun (`partial.py`). Law in `🧪️tests/🟦️.ts`: 5 of 5 pass, the two new ones fail on the previous source. The direct browser actor path got the bound's notice only: no order law.

**Result computed before the lease**
- Typed commands (raster painting): computed on the snapshot taken when the worker mounts, after the lease; a move in between restarts or refuses. Law `a_stroke_overtaken_by_the_deletion_of_its_layer_edits_nothing_else` (not run).
- Text typing fold (writer, layout): values are collected at keystroke time and get their lease later. **Open**, not fixed, no law.
- Host configuration emissions: config only, no document content.

**The five places** (read, not tested)
- Tool-run overlay fold and live follow: check the frontier every step and start over. Handled.
- Picker paged read: no production caller.
- History-preview checkpoint read: its one caller checks the frontier in the same turn.
- Composed-member group preparation and paged child query: fatal if overtaken, **open**; only composed documents reach them (raster has none).

**Still failing tests**
- Document load: the live and `second` test is stale (expects a transient notice; the product shows an operation task). `check` has the newer file.
- Guest callers: two new call sites in `📤️document-transfer-tabs` are not in the named list. Open, needs the author's decision.
- Document library browser: test page calls `store.setThumbnail`, renamed `setThumbnailForHead`. In `check` the **product** caller (`🖼️thumbnail/🌐️browser`) still uses the old name, so no thumbnails are kept there.
- Launch-link hook: runner gives no DOM.

## Text typing and thumbnails (same day, later)

**Typing.** Raster text is not on the typing path: `commitTextEdit` carries the whole value and a layer id and is computed by the retained worker after the lease. Writer and layout are on it. Writer splices carry the text around them and relocate by it, so a moved text is found; if the whole neighbourhood is gone, the text lands at the old offset with `mutation.clamped`. The fault on that path: a typing commit overtaken before it published ended the guest ("original typing transaction publication refused"). Fix in `second` only (`typing.py`): an unpublished typing commit takes the current frontier, and a refused one is no longer fatal. Law `a_run_commits_at_its_own_text_after_another_edit_moved_it` (writer): a collaborator edit during an open run. Not compiled; no law overtakes the commit's own turns. This replaces the "open" entry above.

**Thumbnails** (correction of the earlier entry): `check` did not have them wired at all, so nothing was failing there but the browser test page. Wired now, ported from live (`thumbs.py`), in `check` and `second`.

## Thumbnails from the screen, and the clamp notice (coordinator decision)

`check`: thumbnail wiring removed; the seven files equal `~/.l/raster-bundle` byte for byte.

`second` (`screen-thumbs.py`): the picture is a copy of the canvas a surface already shows (at most 256 px), no program export. Taken while idle, at most once per document every 30 s and on leaving it or the page, dropped on pointer, key or wheel, awaited by no save. Component test 11/11, browser test 1/1 (PNG read by `pngjs`), library browser test 2/2. Limits: only `Paint2dHost` surfaces offer a canvas; the picture is the view as shown (zoom and pan included); not tried in a running shell. The old export path (SVG conversion, its painter and fixtures, and with them the two tests that failed for lack of a DOM) is removed.

`second` (`clamped.py`): text inserted at its old position was visible only as a history badge. The person now gets a sentence in English and German, once per edit. Test 3/3 on the watch; the wiring into the shell is not tested.
