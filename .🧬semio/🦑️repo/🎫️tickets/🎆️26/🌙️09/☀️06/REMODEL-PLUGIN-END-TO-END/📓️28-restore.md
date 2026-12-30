# Restore of a saved reconstruction (status, 28 December)

## Found by reading code and the captured archive (not profiled)
- Fault `retained clone byte progress overflow`: in R the worker authority kept its lifetime receipt in `usize`. L already had `RetainedCloneTotal` (u64). 36,969 drains at about 116 KB is 2^32. No operand was captured at the fault, so attribution is by arithmetic.
- Headless archive: `arm_read_document_archive` caps the answer at `min(DOCUMENT_ARCHIVE_MAXIMUM_BYTES, COMMAND_MAXIMUM_BYTES - 32)` = 8,388,576 bytes (`GUEST_HOST_ANSWER_CEILING_BYTES`). `print_document_pair_bounded` drops the head when the headed pair does not fit. History 8,153,453 bytes plus a head of about 4.1 MB does not fit.
- R lacked the bulk canonical digest (its borrowed record digest emitted one byte per encoder step) and the bounded digest prefix. L had both.
- Replay hotspot: not measured. The native profile build has not finished.

## Changed in R (`~/.rb/rc-bdc1`), not yet compiled
- `🧰️framework/🔨️modules/🧵️job/🦀️.rs` (totals module and re-export), `🧮️totals/` (new, copied from L)
- `.../👷️worker/🎟️authority/🦀️.rs`, `.../👷️worker/🏁️outcome-and-rejection/🦀️.rs`
- `.../🎟️authority/⏱️budget/🧪️tests/`: `🦀️.rs` (one law), `📊️wide-receipt{.json,.schema.json,.test.ts}`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/`: `🦀️.rs`, `🔏️borrowed-digest/{🦀️.rs,🧪️.rs,🔣️bulk.json,🔣️bulk.schema.json,🧪️bulk.test.ts}`, `🔤️text/🧪️tests/{🦀️.rs,🧮️octets.rs,🧪️octet-bulk.test.ts,🧫️octet-bulk.json,🧫️octet-bulk.schema.json}`
- Temporary profile test: `✏️s/🔌️plugins/📸️remodel/…/🛰️synthetic-orbit/🧪️tests/🧩️example/⏱️restore-profile/🦀️.rs` and its `include!` line (test only; remove after profiling)

## Changed in L
- `🧰️framework/🔨️modules/🧵️job/👷️worker/🦀️.rs`: removed a re-export of `OriginalWorkerLifetimeProgress`, which the authority does not define. Not compiled.

## Run
- Bun/AJV oracles in L: bulk, octet-bulk, wide-receipt: 3 pass, 33 assertions.
- No native test of mine has run.
