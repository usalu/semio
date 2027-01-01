# Earlier IFC scalar draft recovery

The property inspector retains a typed draft after an unrelated material or geometry edit. It now re-reads the current property set and requires the same target, stored value, unit and current worker eligibility before it re-enables Apply. A changed value or unit leaves the draft visible and blocks Apply. Recheck preserves the input locale and returns keyboard focus to the input.

The neutral quantity case failed at the missing recheck action in `20270101T113845173Z-59257-0yyj5k`. The current panel, source journal and decimal tests passed 13 cases and 68 assertions in `20270101T114441348Z-77205-awc5eq`. The exact packaged app and worker passed an IFC2X3 quantity draft across an intervening material commit and German-to-English switch. WebIFC independently read the exported concrete name and 275.5 quantity in `20270101T114610547Z-84366-by2ct0`. The ordinary held-label worker and panel cases passed 11 cases and 42 assertions in `20270101T114652511Z-88306-dla3xw` and `20270101T114652491Z-88307-tpnad9`.

The concurrent worker refactor introduced a missing channel import and dropped transfer-phase reporting. The failure reproduced in both build attempts and in strict TypeScript. The channel now provides the existing throttled progress and worker port, and the worker keeps R410's planning progress. Scope and source before/after hashes are in source plan `67a15b08a1b886cfc59b59302996f3e0e99f774a8e7a3e123ae16b2c6119fc26`.

The release journal accepts an already applied source change only when the live file is the pinned postimage and the supplied preimage has the pinned digest. The regression failed first in `20270101T114337785Z-74439-ini6i2`. The combined green run above verified that a later journal resume leaves already installed files untouched.

Two packages matched and were authenticated in `20270101T114337786Z-74440-p73biy`. An ordinary build reproduced all 15 assets and 7,059,581 bytes in `20270101T114740230Z-95754-hr55sa`. Package digest `3ebba60f269c1e3f79becf8bc12eceb841a14d6264445b16506f32a4a67c080e`. The qualification run is `20270101T114525217Z-80284-ahvjcr`, registry `3533d27b5b93dba948bc722ff13a165c36b7f89cf21206ed9edae30946bbf330`. R410 remains the physical Pages release while qualification runs.

Final strict TypeScript passed all three planned source files in `20270101T114730225Z-92962-j7dvxx`. The exact source journal admitted all three live postimages without rewriting them in `20270101T114828939Z-1277-yx3f7k`. Native, Chromium and WebKit qualification passed 113 cases and 618 assertions. The publisher rebuilt ordinary source and staged R411 in the local Pages checkout in `20270101T114956333Z-9424-bexs1r`. Independent verification of all 15 installed files passed in `20270101T115024781Z-10307-4lkga7`. The installed Chromium smoke passed four cases and 31 assertions in `20270101T114956333Z-9424-bexs1r`.

The installed R411 worker retains two deferred evaluators and an 85,176-byte static dependency graph, compared with 85,155 bytes on R410 and 5,019,227 bytes on R406 (`20270101T115501384Z-49763-1v00wr`). A dedicated-worker cancellation probe held a real property read, stopped exactly that worker, retained the pending quantity and acknowledged material bytes, and then reopened the worker and exported both edits exactly (`20270101T115426091Z-43803-8svhp1`). The physical cancellation test `20270101T115406859Z-40395-fpwq4y` and the authenticated R410-to-R411 draft handoff `20270101T115140070Z-14539-6zxomm` are queued.

The authenticated upgrade `20270101T115140070Z-14539-6zxomm` restored one authored material draft offline under both R410 and R411 and exported the exact original on Undo.

Installed Chromium passed the cancellation and retry regression in `20270101T115406859Z-40395-fpwq4y`, one case and seven assertions. It cancelled the held read, preserved the pending quantity and exported material bytes, then rechecked and exported both native changes.

Stock Firefox 162.0.1 passed the exact installed R411 model and canvas workflow, earlier-edition decimal and real inspection, byte-exact downloads, and IFC4 real edit history in `20270101T120323699Z-98696-h9o4z8`.
