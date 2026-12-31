# What holds the memory of a plan

> **Correction, 31 December, 22:05. The peaks below do not describe live's processes.** They were taken in the bare runtime. Live starts every process that reads the graph (commands and slice workers) with a heap set as for 512 MB and with freed pages given back at once (`graphChildEnvironmentV1`). My measuring script left both out. So "way 1" is already in use, and the real peaks are open until the new series is done. What still holds: the results (digests) are the same, and the runtime's allocator holds the memory, not something outside it.

State: 31 December, 20:25. The runs with the switches of the runtime are still missing; nothing has been changed.

**Answer:** about half of the peak is empty room that the runtime keeps for itself. It is not held by anything outside the runtime, and a forced clean-up does not give it back. So the cure is to produce less waste in one process, not to clean up more often.

## What was measured

One component (`semio-hub-stdio-media-component`), import phase and compile step, a new process each time, live's text, on the hub.

| At the peak (89 s, 2,458 MB resident) | MB | Where the figure comes from |
|---|---|---|
| Taken from the system by the runtime's allocator | 2,844 | allocator, "committed" |
| Objects in use | 446 | engine, "heapUsed" |
| Empty room inside the engine's object blocks | about 700 | heap capacity 1,144 less 446 |
| Counted memory outside the objects | 272 | engine, "extra" |
| In blocks, but in neither of the two counts | about 820 | blocks 2,232 less 1,144 less 272 |
| Taken, but in no block | about 610 | 2,844 less 2,232 |

- **Not outside the runtime:** macOS counts 1,681 of 1,701 MB to the runtime's allocator, 9 MB to generated code and under 1 MB to the system's own allocator (another run, one look every 20 s).
- **Not a matter of cleaning up:** with a forced collection before every step the resident memory falls by at most 36 MB, from 2,070 to 2,034 MB.
- **When it grows:** the second walk adds about 1,000 MB, the packages step about 500 MB within a few seconds.

## What is not certain

- The parts are differences between figures of two counters. They can be off by some tens of MB, and "objects in use" is the state after the last collection.
- What the 820 MB are is not known. Candidates are texts, the parser's working memory and compiled functions.
- One component on one machine with 10 cores. A 16 GB Mac may behave differently, because the runtime sizes its heap by the memory it sees.
- The peak varies by about 350 MB from run to run on the same text.

## What is already on its way

The checked walk leaves out the second walk. Measured peak footprint: 1,044 to 1,227 MB instead of 2,023 to 2,371 MB, from the second plan of a set on. The first plan stays at live's level, up to about 2.5 GB.

## Ways to lower the rest

| Way | Expected | Cost and risk |
|---|---|---|
| 1. Switches of the runtime (small heap, heap sized as for 2 GB, pages given back at once) | open, to be measured next | no code of ours changes; more CPU for collections |
| 2. Find the imports with the runtime's own scanner instead of a full TypeScript parse | less waste per file; size unknown | must give exactly the same imports for all 10,000 modules; touches the rule "no runtime dependency", though the scanner is part of the runtime |
| 3. Read and mark in a helper process that ends | the main process stays small | the machine pays the same peak for a short time; helpers exist already and need their 20 s wait mended first |
| 4. Take the imports from the stored graph in the compile step, too | spares about 5 s of CPU and part of the waste | only helps from the second plan on |

**Proposal:** measure way 1 first, because it changes nothing in our code. If a switch brings the first plan clearly down at a small cost in time, use it. Otherwise way 2, with a comparison over all modules before anything else.
