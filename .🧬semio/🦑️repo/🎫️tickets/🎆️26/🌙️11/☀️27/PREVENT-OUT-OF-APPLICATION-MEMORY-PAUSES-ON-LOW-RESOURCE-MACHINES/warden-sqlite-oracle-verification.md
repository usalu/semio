# SQLite host admission oracle verification

The recursive SQLite oracle now returns `never` after earlier hard, queue-order and ramp exits when the minimum exceeds the budget after interactive reserve. Such a request neither admits nor establishes a queue barrier. Its empty-host override now also accounts for half the floor, as the independent TypeScript implementation does. A boundary test covers 26,214, 26,215 and 26,216 MB on a host with a 26,215 MB budget. The hand-authored expectations were corrected, and both 160-case seeded corpora were refreshed because their stored inputs no longer matched the current generator. Every stored expected result was compared with both SQLite and TypeScript before being written.

The `repo test-file` route began capturing a repository snapshot; it was interrupted for capacity. The installed Bun executable was run directly on the two focused test files. The decision suite passed 16 tests, with one native test skipped (no proven-current native evaluator). The host test suite passed 54 and failed 3: its schema probe marks a valid policy copy invalid; its late foreign-pressure case expects a memory wait where the current implementation overrides; and its aged lending case expects queue-order where the current implementation returns memory. These failures existed in the first run before the fixture refresh and were left unchanged. All eight stored-corpus SQLite slices, six stored ramp slices, and six idle-ramp SQLite slices passed. No native build or native parity claim was made.

SHA-256 at verification:

| File relative to `host-capacity/` | SHA-256 |
| --- | --- |
| `🧪️tests/🔮️sqlite/🟦️.ts` | `c9abba53c5eb848ae6633586606c0582af09a2d8eb85e934cd37d256ac5dcbbf` |
| `🧪️tests/🧫️fixtures/🔣️.json` | `413ee633626d31b85a0c1f0af9acbee2a5bbf09a22d1974c4ccf6b937d576238` |
| `📏️decision/🧪️tests/🟦️.ts` | `8886b145f69ca06606a0921de7e7bea7ab1640659534ca15e6e061a511deeed3` |
| `📏️decision/🟦️.ts` | `ff5bc66e023d68905bd210f58ae2690586564117aa00a6384f18c7921bf8c03d` |
| `📏️decision/🎫️queue/🦀️.rs` | `4d22e5d90d2cfbdcf2903aa83e591343ff775be3516d9c0212bb1c45c5aa112e` |
| `🧬️schema/🔣️.json` | `1fa2fe7e6c3a9206fae1481022b5b9ee60bcc2f0fbdd5971aee58d3689568296` |

The build policy at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` hashed `70a40f80366128e1fd230667266896a34a9bd0144d27b4d040865244432096da`.


## Residual test investigation

The schema failure is a defective test input: the invalid-policy list includes an unchanged shallow copy of the valid policy. Ajv and `isHostCapacityV1` both accept that copy and both reject the other five probes. The shared `fair` helper also omits the now-required nullable `attachedImages` property; adding `attachedImages: null` makes the sample valid and does not change the decisions described below.

The current TypeScript decision admits an ordinary idle waiter against part of the floor. A focused Bun evaluation using the fixture policy, a schema-valid fresh sample (`atMs` and evaluation time 3,000,000 ms; 32,768 MB total; 10,000 MB available; normal pressure; zero swap activity and load; null file and attach counters), empty ledger and a batch request arriving at 0 for 5,200 MB returns `admit:override`, with floor 6,553 MB, initial reachable and headroom 3,447 MB, and trace spare -1,753 MB. The reservation projects 4,800 MB free, 1,753 MB below the floor. Policy, host and waiter each passed the closed schema validator. The same test with the later 500 MB local or lent waiter leaves it waiting for memory; the older early-time case waits for the 5,200 MB request and admits the local 500 MB request. The aged lending expectation instead expected the large local request to remain waiting and the lent request to receive `queue-order`.

This result follows TypeScript `📏️decision/🟦️.ts:937`: for a memory refusal the idle override accepts a need up to the lesser of available memory, drained room plus half the floor, and drained budget. The normal admission then subtracts the full 5,200 MB reservation. Rust source `📏️decision/🎫️queue/🦀️.rs:203-212,511` constructs drained room without half the floor and requires the need to fit it. For the same inputs its static branch predicts `wait:memory` for the large request; its refusal records a local waiter, and the lent check at lines 172 and 406 predicts `wait:queue-order` for the later 500 MB request. This is a source comparison, not a native execution result. The current SQLite oracle copied TypeScript half-floor behavior and therefore is not independent evidence that this policy is desirable.

The TypeScript request documentation and schema explicitly describe memory-floor exceptions for an essential elastic first worker and a prerequisite, but this request has neither property. No dedicated policy field or focused test was found that establishes half-floor borrowing by an ordinary idle request. The existing idle-host tests use 4,000 or 1,000 MB available against a 5,000 MB request, so both fail even the physical availability condition and cannot distinguish these rules. The test titled free memory cannot fall below the floor excludes override decisions from its sum. These facts show a concrete floor breach and TS/Rust source mismatch; they do not prove a native executable outcome or that every override path is unsafe.

For protected host headroom, the conservative candidate is to remove the half-floor addition from the ordinary TypeScript idle memory override and its SQLite model, matching the current Rust bound, while preserving the separately documented essential/prerequisite paths. Validate with schema-valid, freshly timestamped cases just below, at and above drained room; retain late local and lent queue assertions; then compare both implementations using an evaluator freshly built from exact current sources when capacity permits. Any other override path needs its own accounting review rather than assuming this candidate covers it.


## Floor reconciliation and final checks

The preceding investigation describes the pre-fix state. A fresh schema-valid boundary regression was added first: with 3,447 MB drained room, a 3,448 MB ordinary request incorrectly admitted with -1 MB spare. After that failure, the TypeScript ordinary idle memory override and SQLite expression were changed to require the request to fit drained room, matching the current Rust source. The regression now checks 3,447 MB fits, while 3,448 and 5,200 MB wait; special essential/prerequisite handling was not changed. Only `corpus-149` and `ramp-corpus-42` needed revised stored decisions; each agreed independently between TypeScript and SQLite. The valid-policy copy in the invalid probe was replaced by a genuinely invalid zero attach maximum, and the shared host helper now supplies the required nullable attach field.

Final pinned Bun runs: decision suite 17 passed, one native test skipped; host suite 57 passed, including the original late foreign-pressure and aged lending assertions. The native evaluator was not built or run; the Rust result remains source-based.

Final SHA-256, relative to `host-capacity/`:

| File | SHA-256 |
| --- | --- |
| `🧪️tests/🔮️sqlite/🟦️.ts` | `47a348afc0e30aac059317cfb7b4bf34dbc8f1d44893e89c1e026acb5a18bbd5` |
| `🧪️tests/🧫️fixtures/🔣️.json` | `a7be826936757d718d65d17d6a748450b276d8cd04a4ab00b96da93e543e0f02` |
| `🧪️tests/🟦️.ts` | `ff290f60a2269062cc7544dad7a616fa71408f04b4e13857506a9c35cc7832e7` |
| `📏️decision/🧪️tests/🟦️.ts` | `796c9b4020386f29fa00447dbd94d738cac4853d8b964a50f7083c992cc80dc1` |
| `📏️decision/🟦️.ts` | `9ecb977fee856c443c135b11d40d83c5a361778bfe773c485115a021d5d1da2c` |
| `📏️decision/🎫️queue/🦀️.rs` | `4d22e5d90d2cfbdcf2903aa83e591343ff775be3516d9c0212bb1c45c5aa112e` |
| `🧬️schema/🔣️.json` | `1fa2fe7e6c3a9206fae1481022b5b9ee60bcc2f0fbdd5971aee58d3689568296` |

The build policy hash remains `70a40f80366128e1fd230667266896a34a9bd0144d27b4d040865244432096da`.
