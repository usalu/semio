# Independent Fleet row refresh

A remembered worker row previously reopened its metric rings after an address or memory record changed. The new reader retains the ring result while its platform, series window, ring inventory, physical revisions and expiry remain valid. A separate memory observation supplies the percentage when rings have no memory sample.

The initial regression failed on the first address edit. The current Fleet suite passed 30 ordinary tests. Six portable transitions cover address, memory, readiness and physical ring changes. Every warm result equals a new cold reader, and SQLite independently reproduced the expected host, duplicate count and metric invalidation on all six transitions. The mounted check also exposes time to first row, full cold read and warm read for each sample. Wall time is strongly influenced by shared storage latency.

[Fixture oracle](verify-row-refresh-contract.py) · [Initial failure](🗑️generated/routes/fleet-row-parts-red.log) · [Rust suite](🗑️generated/routes/fleet-row-parts-expanded.log) · [Mounted store](🗑️generated/routes/fleet-row-parts-mounted.log)

Six further observations with an empty ring directory checked memory appearing, changing, becoming invalid, recovering and disappearing. The retained reader matched a cold reader each time, and SQLite independently reproduced the percentages. The combined suite passed 32 ordinary tests. [Combined Fleet suite](🗑️generated/routes/fleet-memory-refresh-suite.log)
