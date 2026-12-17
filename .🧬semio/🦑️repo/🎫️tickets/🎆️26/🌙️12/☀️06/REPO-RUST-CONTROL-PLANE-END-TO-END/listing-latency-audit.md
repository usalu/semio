# Listing latency audit

The installed release profile reports cli.action 120.314 ms for ticket list (851,684 stdout bytes), 92.177 ms for interaction list (27,664 bytes), and 99.816 ms for goal list. This does not isolate rendering from data access. The comparable interaction time despite much smaller output points to shared work as a plausible contributor, not proof of its proportion. Mesh ensure adds 11–31 ms separately.

Ticket CLI requests id, slug, title, status and prompt through GraphQL (`⌨️cli/🧭️repo-cli/🚦️verbs/🎫️ticket-verbs/🦀️.rs`, ticket_list); GraphQL execution selects the summary index when every requested field is a listing field (`🔗️graphql/⚡️execution/🦀️.rs`, tickets). Interaction CLI directly invokes context.interactions and materializes JSON results (`⌨️cli/🧭️repo-cli/🚦️verbs/📜️history-verbs/🦀️.rs`, interaction_list). Both context methods use the same ticket index (`🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs`); interaction additionally parses raw interaction JSON and builds resources. Ticket output additionally incurs GraphQL selection and substantially more serialization/output.

In `🎫️tickets/📇️index/🦀️.rs`, both paths load and deserialize the entire index, enumerate dated directories, check every cached day and each node via filesystem metadata, materialize Ticket objects, and use up to four scoped workers. `finish` also performs a linear search of the days list for every cached day when retaining current days. Warm reads avoid unchanged document contents but still do the metadata checks. There is no stage-level evidence yet to rank these costs.

Small behavior-preserving candidate: replace the quadratic `days.iter().any` membership check in `finish` with a set of dates, preserving order and index invalidation semantics. It is low-risk but its actual effect depends on day count; profile first. A likely larger shared opportunity is avoiding per-node validation via a reliable change journal, but merely trusting parent directory mtimes misses edits to existing documents and changes correctness. Add low-overhead timings for index load, dated enumeration, validation/rescan, finish/materialization, selection/render and stdout before choosing a larger change. Verify identical ordering, cancellation, external edits and deletion behavior, and benchmark warm and changed index cases.

## Live index shape and landed changes

The retained live listing index contains 7,086,394 bytes, 335 dated entries, 4,374 stamped nodes, and 3,934 ticket rows. It contains 629 rows with recorded interactions. Parsing the JSON independently in Python had a 62.58 ms median. That measures Python's decoder, while the repository uses Rust serde. It identifies the size and multiplicity that a stage-level Rust profile should distinguish `20261216T081536076Z-94859-qkn0c3`.

The interaction context now skips rows with no interactions before computing artifact IDs and reuses the ticket prefix across records. It avoids this work for 3,305 rows in the observed index without changing record order or field encoding. The mixed fixture preserves the source and ticket IDs, goal, kind, and interaction contents across initial, repeated, and changed index reads. The standalone GraphQL filesystem suite passed all five tests against the managed release dependencies `20261216T081845835Z-99324-l1ohrk`. An independent Python check selected the one recorded interaction from the mixed fixture documents `20261216T081829486Z-98989-eythn8`.

A separate native regression demonstrated that a day disappearing after enumeration could expose previously indexed tickets in both summary and interaction listings. The reader now distinguishes a validated day, a replacement, and an unavailable day. All four listing-index Rust tests and the independent SQLite fixture passed after the repair. [Ticket index race evidence](listing-index-day-race.md)

## Read-only stage measurement

The frozen `39c037a69e1d` ticket package ran against the live 7,086,394-byte derived index through a store wrapper that refused writes `20261216T092732437Z-28573-0n52yd`. Both calls returned 3,934 ticket rows. The median wall times were 136.99 ms for the ticket projection and 138.53 ms for its interaction input. Every sample detected at least one changed day. Each projection performed a median 10,910 metadata queries, 253 directory reads, 103 ticket document reads, and one cache read. The cache reads took 7.63–8.04 ms at the median. Timings summed across four possible workers may exceed wall time. This run measures inspection and rebuilding of an existing stale index; a separate private-copy run restores warm conditions without changing the live cache.

The warmed private copy then completed without index repair or ticket document reads `20261216T093328475Z-45982-g6oam7`. The two median projection times were 66.10 ms for tickets and 94.32 ms for interaction input, before GraphQL selection, final public rendering and CLI startup. A typical warm request still performed 9,083 metadata calls and 17 directory reads. The same 3,934 ticket rows were materialized by both paths. These observations measure the substantial scan cost when a sealed day changes, alongside the metadata and projection cost of a warm index.

## Paired source comparison

Nine alternating samples for each workload used warmed private copies of the same starting index. Both copies had zero index repair attempts and zero document reads during measurement. The live index retained its SHA-256 `20261216T101637452Z-33280-b5gtjo`.

| Projection | Frozen rows | Current rows | Frozen median | Current median |
| --- | ---: | ---: | ---: | ---: |
| Tickets | 3,934 | 3,934 | 63.96 ms | 88.34 ms |
| Interaction input | 3,934 | 629 | 81.28 ms | 98.38 ms |

The current interaction projection materialized 629 tickets with interactions. The earlier projection materialized 3,934 and its caller performed the interaction filter. Metadata queries rose from 9,083 to 15,285 on both current projections. Inspection matched the increase to two observations each for 3,101 pruned child paths. A direct document watch can preserve the new child-admission coverage while reducing the repeated metadata calls.

## Compact document watches

A pruned child contributes only an observation of whether its ticket document is a regular file. Missing and nonfile documents use one direct check during a warm listing. Traversed folders continue to carry directory and document stamps. The persisted index now uses version 4. The earlier index failed the compact watch fixture `20261216T102409638Z-54421-386jr1`. SQLite reproduced both neutral watch documents `20261216T102550605Z-60087-bznr9f`, and all seven Rust index tests passed `20261216T102637915Z-61114-xgvb2v`.

The repeat benchmark measured 12,184 metadata calls, 3,101 fewer than the earlier current-source sample. Both comparison runs used warm private copies and observed zero document reads and zero repair attempts. The live index retained the same SHA-256 during the repeat benchmark.

| Projection | Frozen median | Compact watches median |
| --- | ---: | ---: |
| Tickets | 58.48 ms | 67.11 ms |
| Interaction input | 68.15 ms | 68.60 ms |

Both ticket projections produced 3,934 rows. The compact interaction projection produced the 629 relevant rows. These measurements exclude GraphQL rendering, output, and CLI startup.

## Receipt-bound index isolation

The first public paired harness placed its alternate state roots below generated scratch. A sentinel test proved both commands still used checkout state. The machine-state declaration schema accepts at most 120 UTF-16 code units and the earlier generated roots exceeded that limit. The ticket generated root is exactly 120 code units on this checkout. The revised harness claims only an exclusive generated index directory, switches two owned index files atomically outside the timed interval, and requires each signed frontend to rewrite a version-zero sentinel using its actual index reader before timing.

The same-frontend control run `20261216T112620530Z-42407-vlxos4` produced independent version-two files and left the checkout index hash unchanged. Each public verb matched output in 20 of 20 pairs. The release comparison using the corrected harness is `20261216T112640038Z-43174-lx5kho`. The superseded pending run was cancelled before it could switch the shared index version after the new producer settled.
