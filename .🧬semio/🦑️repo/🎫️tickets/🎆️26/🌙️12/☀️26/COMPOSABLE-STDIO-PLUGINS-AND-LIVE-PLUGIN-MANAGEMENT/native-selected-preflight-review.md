# Native selected-preflight review

`🧩️plugins-chat/🦀️.rs:403–407` omits currently resident unselected prerequisites from early compiler work. The detached result guard at 1381–1385 witnesses only selected residents. If an unselected prerequisite disappears during the detached stage, the later recomputed closure can add it to mounting; the fallback preflight at 1542–1543 uses `?`, so its failure aborts independent roots. Witness the entire planned prerequisite closure across detachment, or collect and repartition failures from fallback preflight before publication.

A compiler failure currently drops its already evidence-verified entry at 1342 and clears retained metadata for a dormant owner at 1411. A group whose sole tagged owner fails preflight can then produce `no plugins have tag` at 1443–1445 and lose discoverability, although its tag and dependencies were verified. Keep verified discovery metadata separately from executable admission, and report the failure without erasing that identity. Preserve fail-closed behavior for invalid evidence.

The new preflight reuse compares the candidate identity and manifest, and final Store roster guard remains in publication. Read-only inspection; no build or runtime changes.
