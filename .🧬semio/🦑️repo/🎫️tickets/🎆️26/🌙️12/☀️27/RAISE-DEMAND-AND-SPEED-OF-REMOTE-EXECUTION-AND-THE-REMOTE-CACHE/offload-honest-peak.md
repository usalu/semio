# How large is a compile step for another machine? (28 December, about 02:10; by reading)

- An unmeasured unit carries `semio-peak-mb` = 768 (`offloadUnitPeakMegabytesV1`, `peak.unknownMegabytes`), and the taking worker reserves just that, also for a 7 GB step. The flat 2,048 MB holds only for senders that name nothing.
- The gate's list `cargo-peak-hints` (2,619 crates) holds PREDICTIONS (lines of code or class ceiling; the largest ever left wins), not measurements. The installed `repo` program (built 21 or 22 December) writes it flat; live's code (since 23 December, 04:03) reads `<metadata|linked>/`. So code from the tree finds nothing until the next native version is installed. No fault in the tree, no reading of two layouts.
- Measured: the unit cache's peaks (largest 3.2 GB of 5,224) and the guard's observations: remote units of 7.1 and 5.4 GB.

**Order of sources (`offload-honest-peak-stage`):** measured for the unit; measured for the same crate and kind; predicted, as a careful upper value; else 3 GB. The measured peak of a step comes back from the worker with its result.
**Placement:** on 16 GB at most one step above 6 GB, nothing beside it that does not fit; if no machine fits, at the sender or waiting for a large one, with a line.

**Measured by the hub's guard, 19 to 28 December (lean-builds, `crates-above-3-gb.md`):** `semio_os_mcp_plugin_runtime|host`, a library, up to 7,059 MB and 44 times over its limit, always as a step for another machine; `semio_hub_note_component` 6,137; `repo` 4,174; `bim_model_snapshot` (wasm) 4,037; `draw_member_decode` (wasm) 3,625. So 7.1 and 5.4 GB were one library, no link.
**What a figure holds:** local `maxRSS` = the largest single process of rustc and its linker; on a worker the whole tree, once a second (`👷️worker/🟦️.ts:717`).

**Why does every machine build `semio_os_mcp_plugin_runtime` anew (8.6 to 9.0 GB, m20 and m21, 02:35)?** No fault of the cache found: the view folder is not in the key (tried), the fleet's limit is about 1.3 GB per file and per entry (read; the size of this library was NOT measured, only the publication below speaks for it fitting), no rule naming the crate was found, the fleet's index was not asked, one publication on 26 December is on record (contract 4, no longer valid since 5). Likely: its sources change daily, so each session has a new text. Not proven; the event files of the requesters would show it.
