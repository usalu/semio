# CAD build capacity and disk headroom, December 29 at 16:11 UTC

The local bottleneck is managed memory admission. The first capacity sample had 4,928 MiB physically available, a 2,457 MiB protected floor and −1,638 MiB effective headroom after reservations and compression/swap charges. Memory pressure was normal and no swap-out was reported. Load was 2.48 on 10 cores. A later sample reported −1,498 MiB headroom and 3.87 load. Unused CPU does not admit a compiler while memory remains below the governed requirement.

| CAD operation | Observed state | Relevant capacity |
| --- | --- | --- |
| Building, PID 1132 | Admitted and actively compiling. The process tree contained `rustc` for `semio_ui_contract_budget`. | 1,400 MiB existing grant. |
| Core, PID 62767 | Waiting for the replacement capacity enclosure. No Cargo child observed. | 1,650 MiB request, approximately 3,288 MiB short at the first census. |
| Hub registry fetch, PID 1661 | Live, waiting for its own capacity. No fetch child observed. | 768 MiB request, approximately 2,406 MiB short. |

Core and the registry each showed about 10 MiB RSS for their waiting executor. Retiring a pending request would therefore recover little resident memory and would abandon a required operation. The Building tree is productive. No safely retireable CAD-owned process with material RAM use was found. The official doctor dry run returned no repairs. Its lone orphan flag was PID 27569, which the capacity report identifies as the live worker-status service. It has no CAD ownership and the flag is not an instruction to signal it.

The worktree, active native lane, ticket output and private browser instance are all on device 16777229. The measured free space was 25,520,852,992 bytes, about 23.77 GiB. Against the 13.5 GiB hard floor this leaves about 10.27 GiB before additional data, and the volume is already below the 25 GiB soft watermark. The Building lane `p1c3d7` had 59,199,488 allocated bytes in singly linked regular files and 389,103,616 allocated bytes in shared-link files at the live sample. The latter is not incremental physical consumption by that lane. [Volume and lane sample](/Users/ueli/Documents/semio/.cache/f/runs/20261229T161119188Z-96108-3ma08r/output.log)

The previous exact allocator census recorded 4,096 MiB per new cold lane and 15,786 MiB forecast writes across its then-active four release lanes. The current two running or waiting operations do not supply a new five-lane receipt, so these are scenario bounds. Five overlapping 4 GiB cold bookings would ask for 20 GiB, about 9.73 GiB more than the current free space above the hard floor, before site packing. Two such bookings fit that arithmetic with about 2.27 GiB left, before growth, transient files or other clients. Warm lane reuse and shared units reduce possible writes. The earlier raw plus packed browser release occupied roughly 0.49 GiB nominally and does not forecast the final five-component package or its build scratch. [Prior exact allocator census](cad-energy-lane-dec28.md) · [Measured prior staging components](cad-disk-recovery-dec29.md) · [Measured packed comparators](cad-packed-diagnostic-reclaim-dec29.md)

No processes were signaled and no files were removed.
