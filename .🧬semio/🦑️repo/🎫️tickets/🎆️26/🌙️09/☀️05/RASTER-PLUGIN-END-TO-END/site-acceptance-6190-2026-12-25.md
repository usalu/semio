# Acceptance on 6190 (`site-p190`, served 01:48, checked 01:50 to 02:15)

**Plugin core new, page files old** (same bundle list as 6179: no import progress band, no new loader; the page build of 00:45 had not finished). Built-in browser, background pane, images made in the page, one run each.

## Verdict: not publishable as served
| check | result |
| --- | --- |
| 4 MP JPEG (2304×1728) import | **works**, about 15 s; canvas takes the photo's size |
| reload of that document | **FAILS**: empty document, bar "attached to the folder … Reconnect folder" (reconnect does nothing). The 15.9 MB archive is in IndexedDB; restore refused: `command ingress exceeds 2048 pages`. The served page caps every command at 8 MB; `l2n` `📮️shard-client/📜️wire` allows 80 MB for archive load and merge. **Re-check on a new page bundle** |
| undo after reload (small document) | **FAILS**: ⌘Z never reaches strokes from before the reload; a stroke drawn after it is undone. `undo-follows-person` is in `l2n` and partly page code |
| reload of a small document | works |
| cancel a running import | **works**: task gone, no hang, painting works |
| import after that cancel | **FAILS once** (corrected): one further import, about a minute after the cancel, opened its chooser and took the file, then nothing (no layer, no history, no error, no task). The second try reported earlier was invalid: the File menu had not opened and the click painted a dot. Whether a later try or waiting longer works is not tested |
| blur 5 on a 700×700 image | **works**: preview, "Blur 5" in History, no crash |
| nine tool keys | not judged: the fix is page code |
