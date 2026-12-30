# 🎟️ Disk need in the booking of local builds

## Found (read in the code, 28 December)
- The ledger `🌡️host-capacity/💽️disk-reservations` (projection learned per target, order, live watch, tests, oracle) has **no caller in production**: only its own tests and two other tests open a row. The unit collector reads it and always finds it empty.
- The admission of `repo run`, `repo test` and Cargo through TypeScript books a flat 4 GiB for Cargo, 0 for the rest, and looks at the volume once. Two builds admitted one after the other each see the same free space.
- The native `repo cargo` only looks at free bytes against the watermark when it takes a lane. It books nothing either.
- Inferred, not proven: this is how g1-m08 fell from about 25 GiB to 0.42 GiB at 21:12. Which path that build took was not checked.

## Stage `local-builds-book-disk-stage`
- A heavy build (Cargo, wasm, browser journey) opens a row on the volume of its workspace before it asks for memory: the learned need of its target, never below today's flat value.
- **As delivered it does not wait** (main session, 23:20): `waiting` in `🎟️booking/🔣️.json` is `warn`. The build says that it would have waited and for how much, starts at once, and the record notes it as `wait`. With `wait` the next two lines apply.
- It waits, with a line in English or German and cancellable, while the builds before it could still take the space. The order is kept; a smaller build may pass a larger one that cannot start.
- No deadlock: a build that already holds memory never waits, a nested build shares the row around it, a row of a dead process is dropped.
- The longest wait is 30 minutes; then the build starts and says so. The existing collection and its refusal keep today's flat value.
- After the wait the free space is judged (conditions of the main session, 28 December):
  - **Certain** is only the smallest growth among at least two measured, successful runs of the same package, profile and target on this machine. Growth is what a run added, not its whole product. The ledger cannot tell a warm run from a cold one, hence the smallest: one warm run among the last eight keeps the build from being refused.
  - An estimate or a single run only ever warns.
  - The text names need, free space, the runs measured, what our own collectors can free with which command, and `SEMIO_BUILD_EXPECTED_DISK_BYTES=0` to build in spite of it. The content store is left out while its compaction is paused.
  - `refusal` in `🎟️booking/🔣️.json` is `warn`. Each verdict and what the build then really wrote goes to `disk-reservations/disk-booking-verdicts.jsonl` in the capacity folder. Switching to `refuse` is the main session's decision with that list.
- Failed runs teach nothing. A run that wrote nothing counts as one byte.
- Release and prototype runs are measured apart: the resolved build configuration is part of the key.
- Rows carry no workspace, because the unit collector would otherwise spare the lanes of every running build just when the disk is tight.

## Known limits
- The growth is measured on the whole volume and split between the booked builds. Other writers count as growth, collections as shrinkage. The median of eight runs dampens it.
- The first build of a target still books only the flat value; its row grows while it runs.

## Native half, `native-cargo-books-disk-stage` (depends on the stage above)
- Module `💽️disk/🎟️booking/🦀️.rs` in the existing crate `semio-framework-repo-disk-admission`: no new crate, no lock change. It reads the same policy, texts and cases, and writes the same rows and history.
- One wrapper in `⌨️command/🦀️cargo/🦀️.rs` covers build, test and retained runs. It waits before the compiler partition is held. Metadata calls book nothing; the release transaction books like any other compile run.
- Its hint names only `repo cache gc`, not each cache with its size.
- Checked by reading and by one run on the hub: both halves name the volume of the checkout `/`, so they see each other's rows. Not checked on Windows and Linux.
- Goes to change-sets for the common native candidate, after "green". Installing a new binary is the user's decision.

## Night of 29 December
- First real run of its own test, 03:07, bounded on the hub: 9 of 11. Two faults in the stage, both corrected at 03:11: the build configuration was lost in the comparison with sibling builds (it stands beside the checkout in the key now), and the estimate warning printed a raw key, because the text system refuses values a text does not use.
- Window: 12:30 instead of 06:30 (main session). Before that: the ten neighbouring test files, the types, and one real build of a middle-sized crate on the hub with the stage laid over, to see one booking come and go.
- **One real build, 07:36 to 07:47 on the hub** (`repo cargo … check -p semio-framework-tool-run --locked` inside the admission of the stage, with the hub's real capacity folder): exit 0, 178 crates in 5 min 43 s. Before: 0 booked. During: 1 booked, 4 GiB (the guess for a first build), counted as running. After: 0 booked. The ledger learned 1,033,760,768 bytes. No verdict line, as it should be: such a line is written only when a build would have waited, been warned or been refused.
- The first try (06:07) booked and gave back too, but its build did not start (my call lacked a `--`). It left a sample of 1 byte, because my harness hands on the exit code while the real command throws. Both samples are removed.
- **Correction, 29 December, 08:00:** `planned-grant` (13 tests) has not been judged by any normal run; bounded, 5 of them are red with the stage and with live's admission alike. So "breaks none of the neighbours" holds for what those runs can show, and these 5 can hide something.

## Live, 29 December (landed 09:56:59, text 25846c4624644170)
| Build of `semio-framework-tool-run` on the hub | Before / during / after | Result |
|---|---|---|
| 10:58 to 11:07 | 0 / 1 / 0 booked | failed (live's Rust did not compile, not the booking); entry given back |
| 11:11 to 11:29 | 0 / 1 / 0 booked | exit 0, 178 crates, 16 min 55 s; learned 3,740,188,672 bytes |

No verdict line in either: 40 GiB free, 4 GiB needed. No line "nothing booked".
What was learned swings a lot for the same build: 1.03 GB (07:36) and 3.74 GB (11:11). The ledger counts what the volume loses meanwhile, others' writing included, and it cannot tell a warm build from a cold one. That is why only the SMALLEST of at least two samples may ever refuse. Look at the list before anybody switches `refusal` from `warn` to `refuse`.
