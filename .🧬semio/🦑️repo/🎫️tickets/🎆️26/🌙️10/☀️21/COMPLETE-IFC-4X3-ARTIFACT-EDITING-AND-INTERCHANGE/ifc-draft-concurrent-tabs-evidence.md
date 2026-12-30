# Local IFC draft conflict in two editor tabs

Two real Chromium pages reopened the same local draft revision in the same browser profile. English and German editors made different native Name edits on IFCWALL #16, then issued Save concurrently. The original document gained revision 2 once. The conflicting editor kept its exact authored bytes and saved them as a separate document at revision 1. Fresh pages reopened both branch heads and downloaded their respective exact STEP files.

R280 passed the browser case in `20261230T000658941Z-72840-ie128w`. R281 passed with captured exports in `20261230T000757122Z-75142-78aymx`. Each run verified 14 assertions. The [neutral case](ifc-draft-concurrent-tabs.json) identifies the shared starting occurrence, localized branches and expected revision topology.

Independent WebIFC 0.0.81 verified that each downloaded branch contains all 16 original records, with 15 unchanged and only the Name on #16 edited. The oracle receipt is `20261230T000813310Z-75922-vg3u7r`.

The browser test proves local conflict recovery in one storage origin. Authenticated publication between two users or machines requires its separate native Hub acceptance test.
