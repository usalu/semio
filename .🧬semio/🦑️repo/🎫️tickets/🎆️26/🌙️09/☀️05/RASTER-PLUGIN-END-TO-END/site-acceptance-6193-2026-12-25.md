# Acceptance on 6193 (current page TS, component 01:17), 2026-12-25 about 03:00 to 03:45

Built-in browser, 127.0.0.1, background pane, images made in the page, one run each.

## Works
| check | result |
| --- | --- |
| tool keys with real input (brush, eraser, brush, rectangle select, brush, pencil) | each stroke used the chosen tool; the selection drag did not paint |
| bucket, given a few seconds after its key | fills |
| undo across a reload | the second ⌘Z reverted the bucket fill (see below) |
| 300×300 import into an empty document | canvas takes 300×300, export pixel-exact |
| Export Document, wipe, Import Document | pixel-exact |
| second tab | waits with the notice |
| German | menus, panels, settings |
| about 3 minutes of fast mixed real input (two rounds of ~20 tool changes, undo, redo) | no crash, no stuck command, painting works afterwards |
| 4000×3000 JPEG import | about 12 s, scaled to 2364×1773 |

## Faults
| fault | detail |
| --- | --- |
| Cancel of an import is refused | `cancelTypedOperation … operation cancellation authority does not match`; the 2000² import ran to the end (content has it) |
| Brightness: a typed 40 has no effect and no message was seen | field keeps 40, History "Brightness 0", pixels unchanged. Per colour the range is −1…1 (0.4 applies; not tried here); fix in `filter-amount-limits-on-l2n.patch`, not compiled |
| no progress while importing, "no pixel layer yet" stays | page: my band sat in a strip that only mounts for other reasons. Fixed in `import-visibility-on-l2n.patch`, not in this build |
| scaled-down notice lasts 4 s | page; 12 s in the same patch |
| view not fitted after an import | page; in the same patch |
| fast input | three `refused: completion-unconfirmed` (one undo, two transformSelection) |
| bucket clicked at once after its key | nothing happened, no History entry (once) |
| first ⌘Z after a reload | listed as "Undo", no visible effect within a minute |
| fresh load | History shows "Set Active Example", the document is empty |

## Not done
15 minutes of real work (about 3 minutes done), the other export formats and blend/mask/text/shape on this build (checked on the 6179 build), reopening photo documents (waits for the next component), a tab crash was not seen.
