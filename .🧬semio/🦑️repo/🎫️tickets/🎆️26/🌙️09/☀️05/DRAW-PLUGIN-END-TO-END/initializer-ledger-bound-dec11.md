# Initializer Payload Ledger Bound

The observed 192-shape file is 11,198 logical input bytes. That is not itself a measurement of the initializer fault payload, its registered turn quota, or pages currently held. The failure report does not include those values and cannot establish exhaustion.

The owned job payload ledger defines a canonical maximum page extent of 16,384 bytes, 256 pages and 4,194,304 bytes per operation and per stream, and 67,108,864 bytes process-wide (`job/payload-pages-and-ledger/🦀️.rs:6–12, 125–153`). Reservation charges the exact extent to all five counters; a refused counter rolls back all previous increments and reports the specific admission fault. The initial unheld reservation does not charge a counter: the next eligible turn calls `reserve_original`; the later backing admission allocates that same extent (`job/outcome/builder/🦀️.rs:82–103`). All page transitions additionally require the one-page turn flag to be free.

A concrete diagnosis requires the registered turn quota and exact requested extent alongside reservation state, specific counter refusal, payload-page flag, and offered grant on the actual mounted operation. Neither the 11,198-byte input nor a funded outer retained grant supplies those observations. No source was edited and no test was run.
