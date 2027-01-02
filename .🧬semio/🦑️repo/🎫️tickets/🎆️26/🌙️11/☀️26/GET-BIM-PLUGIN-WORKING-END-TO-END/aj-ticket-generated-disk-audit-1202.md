# Ticket generated-area disk audit, 12:02 UTC

No candidate is established as safe to remove. No generated content was changed. The prior aj-disk-readonly-0147.md also found no custody-safe deletion. A safe owner/pin disposition would be needed before any cleanup; duplicate bytes alone do not prove a path is disposable. Disk relief alone does not resolve the reported host-memory admission wait.

Read-only inventory measured stat.blocks × 512 without traversing symlinks. Allocated blocks are not guaranteed reclaimable physical space on APFS because cloned or snapshot-shared extents can be counted multiple times.

- 🗑️generated/acc: 345,243,648 allocated bytes. Historical acceptance traces include family-open.trace.json, explicitly cited by browser-findings-1223.md, and add.trace.json, cited by edit-turns-1223.md. Preserve pending evidence disposition.
- 🗑️generated/acc1229: 115,441,664 allocated bytes. SHA-256 comparisons show rooms/6349/house/model.energy and rooms/6350/house/model.energy match (one copy 11,198,464 allocated bytes); rooms/6349/x3/late.energy and rooms/6350/x3/late.energy match (one 6,492,160 bytes); many/6350/live.glb and many/6350/reload.glb match (one 12,070,912 bytes). These paths are separate acceptance inputs/outputs, so matching bytes do not establish that either path is unowned or unpinned; no deletion recommended.
- 🗑️generated/components-153.calls: 75,468,800 allocated bytes. The bb36c517123aacb2/loose and 9e29e46775f6f830/loose directories contain 17 byte-identical SHA-256 pairs; one set totals 37,060,608 allocated bytes. Each corresponding call.json explicitly records its own captured loose inputs for a separate linker invocation, so removing one set may damage replay or evidence custody. Preserve unless the owner explicitly retires that capture.
- 🗑️generated/anw: 171,110,400 allocated bytes, including release stage and source custody records; preserve. The x/w/z/y/aa/ab/am/ak/aj/ae/ag/ai/ah/af/ac/ad stage trees are approximately 34 MB allocated each and include source-review objects; preserve.
- 🗑️generated/converge: 35,311,616 allocated bytes of historical run logs. Age alone does not establish that they are unowned or not retained evidence; no deletion recommended.

A limited reference scan covered regular files at ticket root up to 5 MB; a missing reference there is not proof of no dynamic consumers, other pins, or active handles. The captured allocation numbers are upper bounds, not projected actual free-space gains. No process or cache modifications were attempted.
