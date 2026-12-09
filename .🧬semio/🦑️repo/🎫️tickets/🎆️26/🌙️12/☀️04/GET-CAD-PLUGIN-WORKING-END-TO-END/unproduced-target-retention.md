# Unproduced Target Retention

The observed q3049af lane has four exact Cargo target receipts, no published output under those targets, and an empty root provenance directory. The retention owner now accepts a missing destination only after a schema-defined, physical, bounded proof of preparation-only contents. It checks the original receipt and proof again before returning; unknown files, symlinks, nonempty provenance and unrelated unbound provenance still refuse. Existing destination and retained-output handling remains in force. No live lane or state was modified.

The language-neutral fixture and SQLite oracle passed in run 20261209T063800940Z-86662-gb8dtw (1 test, 27 assertions). The actual retirement owner fixture passed in run 20261209T063930671Z-88246-m0dpz4 (6 tests, 61 assertions), including four separate bindings, empty root ledger, a sibling destination marker, and refusal for an unrelated empty ledger. A preliminary real owner fixture revealed missing compiler-lock fixture setup and was corrected before the green run.

Changes: `🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts`, its `🧬️schema/🔣️.json` and `🧪️tests/🚫️unproduced/` fixture and test; plus `💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🎯️lane/🧪️tests/🟦️.test.ts` under the repository library caching tree. Future correct bound-target marker routing is a separate issue.

## Image Custody For Exact Retirement

The managed exact-lane operation now acquires the native fixed-image resource in schema-declared shared mode, so it remains protected against exclusive image operations while unrelated shared image users can coexist. It still checks the mounted backing, exact product identity, Cargo compiler locks, exact lane claim and retention. The kernel flock oracle confirms shared/shared compatibility and exclusive refusal, and the real owner fixture confirms a held compiler lock refuses the same lane. Run 20261209T064323522Z-92606-0iectq passed 7 tests and 65 assertions; the red source-policy test preceded the fix in 20261209T064307257Z-92177-jl9e5i. This is a focused filesystem oracle, not a live image-lease exercise. No live retirement was performed.

## Observed Lane Absence

The managed shared-custody attempt 20261209T064526922Z-94695-4wl3rk returned `refused / identity`, not `removed`. A subsequent read-only probe 20261209T064626107Z-95635-cl7ngm found the q3049af lane, its lane record and profile absent; the Rust home had approximately 21 GiB free according to the accompanying owned observation. The retained per-run logs inspected do not identify which actor removed the lane or establish when it happened. The explicit retirement command therefore cannot be credited with its removal. No further cache action was taken in this investigation.
