# Hidden trash confirmation state

`DocumentLibrary/🟦️.tsx` keeps `purging` independently of the trash panel's visibility. Closing the trash toggle unmounts the confirmation dialog without clearing its ID. Escape then treats the invisible dialog as active instead of closing the library; reopening trash without Escape restores the old confirmation. No deletion occurs without a final click. A mounted test can open a purge confirmation, collapse trash, then verify Escape closes the library and reopening starts at the ordinary purge button rather than the old dialog.

The separate removal-focus verification run `20261230T041859305Z-71295-s4nfe5` remained in host-recovery admission at this check; no passing result is claimed. No product files were edited during this audit.

Trash collapse now clears its pending purge ID and obsolete confirmation focus. The neutral mounted fixture covers Escape after collapse and reopening without a restored confirmation, with a SQLite expected-result check. Focused capacity-managed run `20261230T042124667Z-48561-npzqm8` (session 8441) is waiting for host recovery; because it has not executed, neither red nor green is claimed. The separate delayed-removal focus run remains pending.

Both focused mounted sessions remained in capacity admission at the latest poll. Supplemental source-and-JSDOM oracle `20261230T042251623Z-94783-8y9ukf` executed the actual layout and trash-toggle callbacks and checked moved/displaced focus and clearing only confirmation-specific pending focus. This does not exercise React mounting or replace the pending mounted tests.

A subsequent shared-file update removed parts of this change; the intended hunks were reconciled into the current source without replacing unrelated changes. Source-and-JSDOM focus oracle `20261230T042711758Z-34497-02owhe` passed. The two existing focused mounted runs remain in capacity admission; the earlier thumbnail mounted pass preceded the shared-file update, so current-source mounted verification remains outstanding.
