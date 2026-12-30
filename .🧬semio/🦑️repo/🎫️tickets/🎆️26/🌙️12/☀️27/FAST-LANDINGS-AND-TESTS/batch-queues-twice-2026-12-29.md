# A batch run stands in the hub's line as "interactive" first

29 December 2026, 22:56. Finding for a stage in the native program; nothing changed.

**Measured** at an own, empty gate folder (`SEMIO_HOST_CAPACITY_DIRECTORY`), nothing at the hub's gate: `repo capacity run --memory=64 -- true` files two requests one after the other from the same process.

| Call | first request | second request |
|---|---|---|
| `SEMIO_HOST_CAPACITY_PRIORITY=batch` | interactive, 64 MB | batch, 64 MB |
| the same with `--class=batch` | interactive, 64 MB | batch, 64 MB |

At the hub's gate two runs that booked 1,536 and 2,048 MB both showed 512 MB for the first request. So it seems to ask for the smaller of 512 MB and the booking (inferred from these four runs). It is given back, then the job itself asks as batch.

**What follows.** A batch run disturbs nobody in its second step, but in the first it stands beside the reads of the graph. On 29 December at 22:49 that happened to the main session's graph read. Rule until it is cured (main session): nothing starts at the hub's gate while a read is older than 30 minutes.

**Wanted.** The first request takes the class of the job: the variable, or `--class`; without either it stays as today. Law: the two requests of one run never differ in class. Where the first request is made was not found: not in the TypeScript of the gate (`⌨️command/🟦️.ts` asks once, with the right class), and in the Rust of `📏️decision/🧭️run/🦀️.rs` the class is right too. The process that files both is `repo` itself.
